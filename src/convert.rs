//! Converts EMF and WMF files to PNG through an installed Inkscape or
//! LibreOffice.
//!
//! On Unix, the converter runs in its own process group, and a timeout kills
//! the whole group with the `kill` utility. If `kill` is not installed, only
//! the converter process itself is killed, and a child process that it started
//! can outlive the timeout. On other platforms only the converter process is
//! killed.
//!
//! Because of its own process group, the converter does not get the SIGINT
//! that Ctrl-C sends to the terminal's foreground group. [`stop_on_signals`]
//! makes SIGINT, SIGTERM and SIGHUP kill the group of the conversion that runs
//! and remove its temporary directory before pixctl ends with that signal.

use std::ffi::OsStr;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

use crate::output::Failure;

/// The hint for a missing converter.
pub const MISSING_HINT: &str = "install Inkscape or LibreOffice, or set PIXCTL_CONVERTER";

/// The default time limit for one conversion, in seconds.
pub const DEFAULT_TIMEOUT_SECS: u64 = 60;

/// The supported converter programs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Inkscape,
    LibreOffice,
}

/// A converter program and its kind.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Converter {
    pub kind: Kind,
    pub program: PathBuf,
}

fn convert_failed(input: &Path, message: String, hint: Option<&str>) -> Failure {
    Failure {
        code: "convert_failed",
        message,
        file: Some(input.to_string_lossy().into_owned()),
        hint: hint.map(str::to_string),
        with: None,
    }
}

/// Chooses the kind from the file name of `program`.
fn kind_of(program: &Path) -> Option<Kind> {
    let name = program.file_name()?.to_string_lossy().to_ascii_lowercase();
    if name.contains("inkscape") {
        Some(Kind::Inkscape)
    } else if name.contains("soffice") || name.contains("libreoffice") {
        Some(Kind::LibreOffice)
    } else {
        None
    }
}

fn is_executable(path: &Path) -> bool {
    let Ok(meta) = std::fs::metadata(path) else {
        return false;
    };
    if !meta.is_file() {
        return false;
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        meta.permissions().mode() & 0o111 != 0
    }
    #[cfg(not(unix))]
    {
        true
    }
}

fn on_path(name: &str, path_var: &OsStr) -> Option<PathBuf> {
    std::env::split_paths(path_var).find_map(|dir| {
        if dir.as_os_str().is_empty() {
            return None;
        }
        let plain = dir.join(name);
        if is_executable(&plain) {
            return Some(plain);
        }
        let exe = dir.join(format!("{name}.exe"));
        is_executable(&exe).then_some(exe)
    })
}

/// Finds a converter from the values of `PIXCTL_CONVERTER` and `PATH`.
///
/// A non-empty `explicit` value wins. Its name must be a supported tool, or
/// the result is `convert_failed`. Otherwise `inkscape`, `soffice` and
/// `libreoffice` are looked up on `path_var`, in that order. `Ok(None)` means
/// that no converter is installed.
pub fn find_in(
    explicit: Option<&OsStr>,
    path_var: Option<&OsStr>,
) -> Result<Option<Converter>, Failure> {
    if let Some(value) = explicit.filter(|v| !v.is_empty()) {
        let program = PathBuf::from(value);
        let value = value.to_string_lossy();
        return match kind_of(&program) {
            Some(kind) => Ok(Some(Converter { kind, program })),
            None => Err(Failure {
                code: "convert_failed",
                message: format!("unknown converter in PIXCTL_CONVERTER: {value}"),
                file: None,
                hint: Some("use Inkscape or LibreOffice (soffice)".to_string()),
                with: None,
            }),
        };
    }
    let Some(path_var) = path_var else {
        return Ok(None);
    };
    for (name, kind) in [
        ("inkscape", Kind::Inkscape),
        ("soffice", Kind::LibreOffice),
        ("libreoffice", Kind::LibreOffice),
    ] {
        if let Some(program) = on_path(name, path_var) {
            return Ok(Some(Converter { kind, program }));
        }
    }
    Ok(None)
}

/// Parses `PIXCTL_CONVERT_TIMEOUT_SECS`. A missing value, or one that is not a
/// positive integer, gives the default of 60 s.
pub fn parse_timeout(value: Option<&str>) -> Duration {
    let secs = value
        .and_then(|v| v.trim().parse::<u64>().ok())
        .filter(|s| *s > 0)
        .unwrap_or(DEFAULT_TIMEOUT_SECS);
    Duration::from_secs(secs)
}

/// Sends SIGKILL to the process group `group` with the `kill` utility.
#[cfg(unix)]
fn kill_group(group: u32) {
    for kill in ["/bin/kill", "/usr/bin/kill"] {
        let status = Command::new(kill)
            .args(["-KILL", "--"])
            .arg(format!("-{group}"))
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status();
        if status.is_ok_and(|s| s.success()) {
            return;
        }
    }
}

/// Kills the converter and, on Unix, its process group. The caller reaps it.
fn kill_tree(child: &mut std::process::Child) {
    #[cfg(unix)]
    kill_group(child.id());
    let _ = child.kill();
}

/// The conversion that runs now: its temporary directory and, once the
/// converter has started, its process group (the converter's PID).
#[cfg_attr(not(unix), allow(dead_code))]
struct Active {
    dir: PathBuf,
    group: Option<u32>,
}

/// The conversion that runs now, read by the signal thread. Conversions run
/// one at a time, so one slot is enough.
static ACTIVE: Mutex<Option<Active>> = Mutex::new(None);

fn active() -> MutexGuard<'static, Option<Active>> {
    ACTIVE.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Owns the temporary directory of one conversion and publishes it in
/// [`ACTIVE`] for as long as it exists.
///
/// The drop removes the directory and clears [`ACTIVE`] under one lock, so a
/// signal either finds the directory published or finds it already removed.
struct Scope {
    tmp: Option<tempfile::TempDir>,
}

impl Scope {
    fn enter(tmp: tempfile::TempDir) -> Self {
        *active() = Some(Active {
            dir: tmp.path().to_path_buf(),
            group: None,
        });
        Scope { tmp: Some(tmp) }
    }

    fn path(&self) -> &Path {
        self.tmp.as_ref().map_or(Path::new(""), |t| t.path())
    }

    /// Starts `cmd` and publishes its process group. The lock is held across
    /// the start, so a signal cannot fall between the start and the record.
    fn spawn(&self, cmd: &mut Command) -> std::io::Result<std::process::Child> {
        let mut slot = active();
        let child = cmd.spawn()?;
        if let Some(a) = slot.as_mut() {
            a.group = Some(child.id());
        }
        Ok(child)
    }
}

impl Drop for Scope {
    fn drop(&mut self) {
        let mut slot = active();
        drop(self.tmp.take());
        *slot = None;
    }
}

/// Removes `dir`, retrying for a short while: a killed converter can still
/// finish a write after the kill was sent.
#[cfg(unix)]
fn remove_dir(dir: &Path) {
    for _ in 0..40 {
        match std::fs::remove_dir_all(dir) {
            Err(e) if e.kind() != std::io::ErrorKind::NotFound => {
                std::thread::sleep(Duration::from_millis(25));
            }
            _ => return,
        }
    }
}

/// Makes SIGINT (Ctrl-C), SIGTERM and SIGHUP stop a running conversion.
///
/// A background thread waits for the first of these signals. It then kills
/// the process group of the conversion that runs, if any, removes its
/// temporary directory, and ends pixctl with the default action of the signal,
/// so the parent sees the signal (a shell reports status 130 for Ctrl-C). The
/// lock on [`ACTIVE`] is kept until the end, so no new conversion starts.
///
/// Call it once, from `main`. On other platforms it does nothing: there the
/// converter shares the console with pixctl and gets Ctrl-C itself.
pub fn stop_on_signals() {
    #[cfg(unix)]
    {
        use signal_hook::consts::{SIGHUP, SIGINT, SIGTERM};
        let Ok(mut signals) = signal_hook::iterator::Signals::new([SIGINT, SIGTERM, SIGHUP]) else {
            return;
        };
        let _ = std::thread::Builder::new()
            .name("pixctl-signals".to_string())
            .spawn(move || {
                let Some(sig) = signals.forever().next() else {
                    return;
                };
                let mut slot = active();
                if let Some(a) = slot.take() {
                    if let Some(group) = a.group {
                        kill_group(group);
                    }
                    remove_dir(&a.dir);
                }
                let _ = signal_hook::low_level::emulate_default_handler(sig);
                std::process::exit(128 + sig);
            });
    }
}

/// Converts `input` to a PNG in a temporary directory and decodes it.
///
/// The converter is killed when it runs longer than `limit`. The temporary
/// directory is removed on every path, and by [`stop_on_signals`] when a
/// signal ends pixctl during the conversion.
pub fn to_png(
    conv: &Converter,
    input: &Path,
    limit: Duration,
) -> Result<image::DynamicImage, Failure> {
    let name = conv
        .program
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_else(|| conv.program.display().to_string());
    let fail = |msg: String| convert_failed(input, format!("{name}: {msg}"), None);

    let tmp = Scope::enter(
        tempfile::Builder::new()
            .prefix("pixctl-convert")
            .tempdir()
            .map_err(|e| fail(format!("cannot create a temporary directory: {e}")))?,
    );

    // A relative path that starts with `-` would be read as an option.
    let input = if input.is_absolute() {
        input.to_path_buf()
    } else {
        Path::new(".").join(input)
    };
    let mut cmd = Command::new(&conv.program);
    #[cfg(unix)]
    {
        use std::os::unix::process::CommandExt;
        cmd.process_group(0);
    }
    let produced = match conv.kind {
        Kind::Inkscape => {
            let out = tmp.path().join("out.png");
            let mut export = std::ffi::OsString::from("--export-filename=");
            export.push(&out);
            cmd.arg(&input).arg("--export-type=png").arg(export);
            out
        }
        Kind::LibreOffice => {
            let mut name = input.file_stem().unwrap_or_default().to_os_string();
            name.push(".png");
            cmd.args(["--headless", "--convert-to", "png", "--outdir"])
                .arg(tmp.path())
                .arg(&input);
            tmp.path().join(name)
        }
    };
    cmd.stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    let mut child = tmp
        .spawn(&mut cmd)
        .map_err(|e| fail(format!("cannot start the converter: {e}")))?;

    let start = Instant::now();
    let status = loop {
        match child.try_wait() {
            Ok(Some(status)) => break status,
            Ok(None) => {}
            Err(e) => {
                kill_tree(&mut child);
                let _ = child.wait();
                return Err(fail(format!("cannot wait for the converter: {e}")));
            }
        }
        if start.elapsed() >= limit {
            kill_tree(&mut child);
            let _ = child.wait();
            return Err(fail(format!(
                "timed out after {} s and was killed",
                limit.as_secs()
            )));
        }
        std::thread::sleep(Duration::from_millis(50));
    };
    if !status.success() {
        return Err(fail(format!("failed with {status}")));
    }
    if !produced.is_file() {
        return Err(fail("exited successfully but wrote no PNG".to_string()));
    }
    image::open(&produced).map_err(|e| fail(format!("wrote a PNG that cannot be decoded: {e}")))
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;
    use std::os::unix::fs::PermissionsExt;

    fn stub(dir: &Path, name: &str) -> PathBuf {
        let p = dir.join(name);
        std::fs::write(&p, "#!/bin/sh\n").unwrap();
        std::fs::set_permissions(&p, std::fs::Permissions::from_mode(0o755)).unwrap();
        p
    }

    #[test]
    fn explicit_value_picks_each_kind() {
        let c = find_in(Some(OsStr::new("/x/my-Inkscape")), None)
            .unwrap()
            .unwrap();
        assert_eq!(c.kind, Kind::Inkscape);
        assert_eq!(c.program, PathBuf::from("/x/my-Inkscape"));
        for n in ["soffice", "/o/libreoffice7"] {
            assert_eq!(
                find_in(Some(OsStr::new(n)), None).unwrap().unwrap().kind,
                Kind::LibreOffice
            );
        }
    }

    #[test]
    fn unknown_explicit_name_is_convert_failed_with_hint() {
        let f = find_in(Some(OsStr::new("gimp")), None).unwrap_err();
        assert_eq!(f.code, "convert_failed");
        assert!(f.hint.unwrap().contains("Inkscape"));
    }

    #[test]
    fn empty_explicit_value_falls_back_to_path() {
        let d = tempfile::tempdir().unwrap();
        stub(d.path(), "soffice");
        let c = find_in(Some(OsStr::new("")), Some(d.path().as_os_str()))
            .unwrap()
            .unwrap();
        assert_eq!(c.kind, Kind::LibreOffice);
    }

    #[test]
    fn explicit_value_wins_over_a_converter_on_path() {
        let d = tempfile::tempdir().unwrap();
        stub(d.path(), "inkscape");
        let c = find_in(Some(OsStr::new("/x/soffice")), Some(d.path().as_os_str()))
            .unwrap()
            .unwrap();
        assert_eq!(
            (c.kind, c.program),
            (Kind::LibreOffice, PathBuf::from("/x/soffice"))
        );
    }

    #[test]
    fn path_order_is_inkscape_soffice_libreoffice() {
        let d = tempfile::tempdir().unwrap();
        let path = d.path().as_os_str();
        assert_eq!(find_in(None, Some(path)).unwrap(), None);
        stub(d.path(), "libreoffice");
        let c = find_in(None, Some(path)).unwrap().unwrap();
        assert_eq!(c.program, d.path().join("libreoffice"));
        stub(d.path(), "soffice");
        let c = find_in(None, Some(path)).unwrap().unwrap();
        assert_eq!(c.program, d.path().join("soffice"));
        stub(d.path(), "inkscape");
        let c = find_in(None, Some(path)).unwrap().unwrap();
        assert_eq!(
            (c.kind, c.program),
            (Kind::Inkscape, d.path().join("inkscape"))
        );
    }

    #[test]
    fn empty_path_entries_are_skipped() {
        // An empty entry means the current directory in a lookup; skip it.
        let name = format!("pixctl-empty-entry-{}", std::process::id());
        stub(Path::new("."), &name);
        let found = on_path(&name, OsStr::new(":"));
        std::fs::remove_file(&name).unwrap();
        assert_eq!(found, None);
    }

    #[test]
    fn non_executable_file_on_path_is_ignored() {
        let d = tempfile::tempdir().unwrap();
        std::fs::write(d.path().join("inkscape"), "").unwrap();
        assert_eq!(find_in(None, Some(d.path().as_os_str())).unwrap(), None);
    }

    #[test]
    fn timeout_parsing_falls_back_to_60() {
        assert_eq!(parse_timeout(None), Duration::from_secs(60));
        assert_eq!(parse_timeout(Some("5")), Duration::from_secs(5));
        for bad in ["0", "-3", "abc", "", "1.5"] {
            assert_eq!(parse_timeout(Some(bad)), Duration::from_secs(60), "{bad}");
        }
    }
}
