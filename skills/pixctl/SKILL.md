---
name: pixctl
description: Use when adding, replacing or reviewing a raster image in a repository, such as a screenshot, a PNG, JPEG or WebP diagram or an EMF or WMF file, that is shown in a README or other Markdown page, and when text in an image is too small, an image is too wide or has a transparent background, or CI reports a pixctl failure.
---

# pixctl

A page shows a wide image shrunk to its column, so text that is readable in the
file can be too small for the reader. `pixctl` measures the image at the size at
which Markdown pages show it, and prepares it for display.

**An image is finished when `check` exits 0 on the committed file and you looked
at each `REVIEW`, or when you reported what is left to the user.** An image that
"may be hard to read" is not finished.

## Steps

1. Keep the original outside the documentation directory. `fit` does not
   overwrite its input. If only the committed image exists, run `pixctl check`
   on it: when it prints `frame and padding present`, it is already fitted, so
   look for its original. Otherwise move it out first.
2. Run:

   ```sh
   pixctl inspect incoming/flow.png
   pixctl fit incoming/flow.png --out docs
   pixctl check docs/flow.png
   ```

3. For each `FAIL`, use the table below, then repeat step 2.
4. Link the fitted file in the page, and look at it. Report the last result of
   `check`.

`fit` exits 0 when it wrote a file. That is not a validation: only `check` tells
whether the image is readable.

## Fix a failure

| Check           | Fix                                                                                                                                                                                                 |
| --------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `width`         | See "Too wide" below. `fit` does not make an image smaller.                                                                                                                                         |
| `min-font-size` | If all the text looks readable, see "`min-font-size` fails" below first. Otherwise, get the image again with larger text or less content. See "Too wide" below when the image is wider than 800 px. |
| `opaque`        | Run `pixctl fit`. It puts the image on white. Look at the result: light text can disappear.                                                                                                         |
| `framed`        | Run `pixctl fit` on the original, not on a file that is already fitted.                                                                                                                             |

- **Too wide:** `inspect` prints the width and the font size of the original.
  Calculate `font size × 766 ÷ width`.
  - 11 or more: resize a copy of the original to a width of 766 px, then run
    `fit` on the copy.
  - Less than 11: resizing cannot help. If the image is a diagram and its source
    exists, lay it out from top to bottom, or export it as SVG. If it is a
    screenshot, take it again in a narrower window, or crop it to the part that
    matters. If you can do none of these, ask the user for a better image.
  - The font size is `?` or is marked `(low)`: look at the image. If it has no
    text, resize a copy. If it has text, resize a copy, look at the result at
    its real size, and report whether the text is readable.
- **`REVIEW`:** the font size is not certain, or some smaller text can be below
  11 px. Look at the fitted image and report what you see. `check` exits 0 for a
  `REVIEW`, but 1 with `--strict`, which a CI job can use.
- **`min-font-size` fails, but all the text looks readable:** `pixctl` reads
  fonts with short letters, such as Calibri and Consolas, too small: Calibri
  often by 10 to 20 %, Consolas usually by less. Look for the font sizes in the
  source of the image, and take the smallest size that the image shows.
  - You find it: run `check` on this image alone with `--font-px`, and accept
    its result, also a `FAIL`. The image is finished when this command exits 0.
    Report the size, where you found it, and that `check` without the option
    still fails, for example in a CI job.
  - You do not find it: the `FAIL` stays. Report that the text looks readable to
    you, and ask the user for the font size.
- **`--font-px`:** it takes the font size that is set in the source of the image
  (not the height of a letter), in pixels of the file that you pass. If the
  image was scaled, scale the number too. It replaces the measurement of every
  image in the command, and smaller text is then not checked. Never pass a size
  that you estimated from the image or chose to get a `PASS`, and never add the
  option to a command that checks other images.
- **EMF and WMF:** `pixctl` needs Inkscape or LibreOffice to read them.

For an SVG file, use [`diagctl`](https://github.com/driftsys/diagctl).

`pixctl check --help` lists the options of `check`. Exit code 1 means that a
check failed, and 2 that the command could not do its work: read the message.

If `pixctl` is not installed, ask the user before you install it
(<https://github.com/driftsys/pixctl#install>). Without it, say that the image
was not checked.
