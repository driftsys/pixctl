use clap::Parser;
use pixctl::cli::{Cli, Command};
use pixctl::{check, convert, fit_cmd, inspect, output};
use std::io::IsTerminal;

fn main() {
    let cli = Cli::parse();
    convert::stop_on_signals();
    let code = match cli.command {
        Command::Inspect {
            images,
            json,
            font_px,
        } => inspect::run(
            &images,
            json,
            font_px,
            &mut std::io::stdout().lock(),
            &mut std::io::stderr().lock(),
        ),
        Command::Fit {
            images,
            out,
            format,
            font_px,
            json,
        } => fit_cmd::run(
            &images,
            &out,
            format,
            font_px,
            json,
            &mut std::io::stdout().lock(),
            &mut std::io::stderr().lock(),
        ),
        Command::Check {
            images,
            strict,
            font_px,
            json,
            ..
        } => check::run(
            &images,
            strict,
            font_px,
            json,
            output::color_enabled(
                std::io::stdout().is_terminal(),
                std::env::var("NO_COLOR").ok().as_deref(),
                std::env::var("CLICOLOR_FORCE").ok().as_deref(),
            ),
            &mut std::io::stdout().lock(),
            &mut std::io::stderr().lock(),
        ),
    };
    std::process::exit(code);
}
