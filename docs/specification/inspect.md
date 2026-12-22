# `inspect` — requirements

Scope source: [pixctl#1](https://github.com/driftsys/pixctl/issues/1).
Implemented in milestone M1. Decisions:
[AD-0001](../decisions/0001-font-estimate-heuristic.md) to
[AD-0011](../decisions/0011-k-calibration-rule.md),
[AD-0016](../decisions/0016-json-envelope-and-human-output.md) for the output,
[AD-0018](../decisions/0018-line-grouping-filter-then-region.md) and
[AD-0019](../decisions/0019-confidence-counts-text-lines.md) for the text lines.

## Display contract

- The display column is 800 px wide. The minimum displayed font size is 11 px.
- `fit` adds 16 px padding and a 1 px `#d0d7de` frame on each side, so the
  content width budget is 766 px.
- An image whose longer side is at most 64 px is an icon.

## Command

`pixctl inspect <image>... [--json] [--font-px F]`

- For each image, `inspect` reports the width, the height, whether any pixel is
  transparent (alpha < 255), the font estimate with its confidence, the rule,
  the scale factor and the output width.
- Supported input formats are PNG, JPEG, BMP, GIF, TIFF and WebP. EMF and WMF
  files are converted to PNG with an external converter
  ([AD-0008](../decisions/0008-emf-wmf-external-converter.md)). The report of a
  converted file names the file name of the converter program: the JSON
  `converter` field, and `via=<name>` at the end of the plain line. Other
  formats have neither.
- `--font-px F` replaces the estimate for every input. `F` is a positive number
  and may be a decimal. The CLI rejects `0`, negative values and non-numbers
  with exit `2`.
- Without `--json`, `inspect` prints one line per image, then a summary line
  `N images: a icon, b unchanged, c upscale, d too-small, e oversize`. The
  summary line is left out when no image loaded. With `--json`, it prints the
  envelope in [output.md](output.md), with one result per image that loaded and
  the summary `{images, icon, unchanged, upscale, too_small, oversize}`.
- An image that fails to load is reported as a coded error
  ([output.md](output.md)) and left out of the results. The other images are
  still reported. The exit code is `2` when any image fails or the output cannot
  be written, and `0` otherwise.
- A low confidence is not a failure: `inspect` exits `0` for it.

## Rules

- `icon`: the longer side is at most 64 px.
- `oversize`: the width is above 766 px.
- `upscale`: the font is below 11 px and is known with high confidence (or set
  by `--font-px`), and a factor of 1.5 or 2 fits in 766 px and brings the font
  to at least 11 px.
- `too-small`: the font is below 11 px, is known with high confidence, and no
  allowed factor meets both conditions above.
- `unchanged`: every other case, including an unknown or low-confidence font.

## Estimator accuracy

- On the generated fixtures at 11 px and above, the estimate is within ±1.5 px
  of the em size. On an enlarged fixture, the tolerance grows with the scale.
- On noise, speckle and blank images, the estimate has low confidence.

## Terminology

`inspect` reports only the confidence, `high` or `low`. It produces no review
status.
