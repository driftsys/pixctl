# `inspect` — design

Requirements: [specification/inspect.md](../specification/inspect.md).

## Components

One crate. `src/lib.rs` declares the modules; `src/main.rs` is thin glue that
parses the arguments, calls the commands. `check` and `fit` are in
[check-fit.md](check-fit.md).

| Module                                 | Purpose                                                                                                |
| -------------------------------------- | ------------------------------------------------------------------------------------------------------ |
| [`cli.rs`](../../src/cli.rs)           | `clap` definitions; validates `--font-px` (positive, finite)                                           |
| [`contract.rs`](../../src/contract.rs) | display contract constants and version ([AD-0002](../decisions/0002-contract-constants.md))            |
| [`load.rs`](../../src/load.rs)         | decodes to RGBA8; `has_alpha` is true when any pixel has alpha < 255; `flatten_to_gray`                |
| [`convert.rs`](../../src/convert.rs)   | finds Inkscape or LibreOffice and converts EMF/WMF to PNG with a time limit ([convert.md](convert.md)) |
| [`font.rs`](../../src/font.rs)         | pure `estimate(&GrayImage) -> FontEstimate`                                                            |
| [`rule.rs`](../../src/rule.rs)         | pure `plan(w, h, font_px: Option<f32>) -> Plan`                                                        |
| [`output.rs`](../../src/output.rs)     | JSON envelope, coded `Failure`, colour and counts ([output.md](output.md))                             |
| [`inspect.rs`](../../src/inspect.rs)   | builds one `Report` per image, prints plain lines or JSON                                              |

## Interfaces

- `contract`: `CONTRACT_VERSION = 1`, `COLUMN = 800`, `MIN_FONT_PX = 11`,
  `TARGET_FONT_PX = 12`, `PADDING = 16`, `FRAME = 1`, `FRAME_COLOUR = #d0d7de`,
  `ICON_MAX = 64`, `CONTENT_WIDTH = COLUMN − 2 × (PADDING + FRAME) = 766`.
- `load::load(path) -> Result<Loaded { rgba, has_alpha, converter }, Failure>`.
  Paths ending in `.emf`/`.wmf` (any case) are converted to PNG through
  `convert::find_in` and `convert::to_png` (`unsupported_type` when no converter
  is found, `convert_failed` when it fails); a file that cannot be opened or
  decoded gives `read_failed`. Errors carry the path ([output.md](output.md)).
- `load::flatten_to_gray(&RgbaImage) -> GrayImage` composites onto white and
  converts to greyscale.
- `font::estimate` returns `px: Option<f32>`, `confidence: High | Low`, the
  `lines` and `glyphs` counts, and `small_px: Option<f32>`.
- `rule::plan` returns `Plan { rule, factor, output_width }`. `None` as the font
  never produces an upscale.
- `inspect::run(images, json, font_px, out, err) -> i32`.

## Font estimator

1. `inspect` flattens the RGBA image onto white and converts it to greyscale.
2. A local Otsu threshold splits the pixels; the majority class is the
   background, so light-on-dark text also works
   ([AD-0010](../decisions/0010-local-otsu-threshold.md)).
3. 8-connected components are kept as glyphs when their height is 4–200 px,
   their aspect (width ÷ height) is 0.1–3, their area is at least 6 px and their
   fill (area ÷ bounding-box area) is at least `MIN_FILL`. The fill filter
   removes large thin outlines; small ones pass it. Then every component taller
   than `MAX_HEIGHT_RATIO` × the median height of the remaining ones is dropped.
   This median weights each glyph by its height, so small marks do not set it
   while their summed heights are below those of the text.
4. Glyphs are grouped into text lines
   ([AD-0018](../decisions/0018-line-grouping-filter-then-region.md)). A line
   has a bounding box and a core band, which runs from the mean top row to the
   mean bottom row of its glyphs. Every glyph starts as its own line. In order
   of left edge, a line joins an earlier one when:
   - their core bands overlap by at least `MIN_OVERLAP` × the shorter core
     height, and
   - its left edge is at most `MAX_GAP` × the taller core height to the right of
     the earlier line's right edge.

   The pass repeats on the resulting lines until nothing merges, at most
   `MAX_PASSES` times. This cap, and a search limited to lines within reach,
   bound the cost on noisy images.
5. A text line has two or more glyphs. When there is at least one text line, the
   lines of one glyph (a dot, a punctuation mark or a marker) are dropped with
   their glyph ([AD-0019](../decisions/0019-confidence-counts-text-lines.md)).
6. The ascent of a line spans from its baseline (the lower median of the bottom
   rows of its glyphs) to its highest glyph top, so descenders do not count
   while at most half of the glyphs have one. `px = median ascent × K`, with
   `K = 1.332` ([AD-0011](../decisions/0011-k-calibration-rule.md)). Font px
   means the CSS em size.
7. Confidence is `high` when all of these hold; otherwise it is `low`:
   - every line is a text line, and there are at least `MIN_LINES` (3);
   - they hold at least `MIN_GLYPHS` (20) glyphs;
   - at least `MIN_GLYPH_SHARE` (0.3) of all components pass the size, aspect
     and fill filters of step 3 (speckle noise is mostly smaller specks);
   - the coefficient of variation of the ascents is below `MAX_CV` (0.35).

   Short text, and mixed text sizes that reach `MAX_CV`, therefore get `low`
   ([AD-0020](../decisions/0020-keep-the-confidence-minimums.md)).

   `small_px` is the size of clearly smaller text: with the lines sorted by
   ascent, it is `K` × the ascent at which they hold `MIN_SMALL_PERCENT` (5) of
   the glyphs. It is set only when that ascent is at most `MAX_SMALL_RATIO`
   (0.65) × the median ascent. Only `check` uses it
   ([AD-0021](../decisions/0021-small-text-is-a-review.md)).

   With no line, `px` is `null`. The reported `lines` and `glyphs` count the
   lines that step 5 keeps and their glyphs.

Known limitations:

- The estimate is one median size. When the text sizes differ and the variation
  stays below `MAX_CV`, smaller text can be below the limit while the result is
  confident. `check` returns `REVIEW` when the median size passes and the
  smaller text displays below 11 px, is at most 0.65 times as high as the median
  and holds at least 5 % of the glyphs
  ([AD-0021](../decisions/0021-small-text-is-a-review.md)). Other smaller text
  passes, and `inspect` and `fit` use the median size only.
- A small icon, checkbox or box beside the text joins its line. When it is
  taller than the letters, the estimate can be too large
  ([pixctl#16](https://github.com/driftsys/pixctl/issues/16)).
- A dense dot grid beside the text can give lines of dots that outnumber the
  text lines, so the estimate is the size of the dots, and a very dense grid
  gives it with high confidence
  ([pixctl#16](https://github.com/driftsys/pixctl/issues/16)).
- Text without capitals, ascenders and digits on most lines reads too small, by
  about 20 to 30 % in the fixture faces.
- Chinese and Japanese text, and strongly reduced text whose letters merge, read
  too large. Fonts with short ascenders read too small
  ([AD-0011](../decisions/0011-k-calibration-rule.md)).

The threshold values and their justification are in the doc comments of the
constants in [`src/font.rs`](../../src/font.rs).

## Rule

`plan` checks, in order: icon, oversize, then the font. See
[AD-0004](../decisions/0004-upscale-rule.md) for the upscale rule and
[AD-0009](../decisions/0009-output-width.md) for the output width. `inspect`
passes `None` to `plan` when the estimate has low confidence and no `--font-px`
is given.

## Output

- JSON: the envelope in [output.md](output.md), schema `pixctl/inspect/v1`.
  `results` is one object per image that loaded, with `path`, `width`, `height`,
  `alpha`, `font { px, confidence, lines, glyphs, source }`, `rule`, `factor`,
  `output_width`, and `converter` (the file name of the converter program) for
  an EMF/WMF input only. `source` is `estimate` or `override`. With `--font-px`,
  confidence is `high` and `lines`/`glyphs` are `0`. Rules are kebab-case.
  `path` is written with invalid UTF-8 replaced by U+FFFD, so one path never
  stops the output. `summary` is
  `{images, icon, unchanged, upscale, too_small, oversize}`, counted over the
  results.
- Plain: one line per image, with the font shown as `<px>px` or `?px`, ending
  with `via=<name>` for a converted input, then
  `N images: a icon, b unchanged, c upscale, d too-small, e oversize` when at
  least one image loaded.
- Load failures are coded errors. They go to stderr as `pixctl: <message>` and,
  with `--json`, into `errors`.

## Testing

- `tests/support/mod.rs` renders known text with `ab_glyph` and three open fonts
  committed in [`tests/fonts/`](../../tests/fonts/README.md) (DejaVu Sans,
  Liberation Sans, Noto Sans), so the em size is exact.
- Load-test images are generated into a temp directory at test time instead of
  committed binaries.
- `tests/font_accuracy.rs` checks the ±1.5 px acceptance (scaled for the
  enlarged fixture), also with marks beside the text, low confidence on noise
  and speckle images, and a time limit on an image with 100,000 components.
  `tests/diagram_corpus.rs` is the accuracy gate: on the diagram corpus, fewer
  than 2 % of the confident estimates may be wrong by more than 2 px, and at
  least 250 images must be confident. `tests/screenshots.rs` records the
  estimates on 20 screenshots with exact labels. `tests/inspect.rs` covers the
  command, the envelope, blank and transparent images, and mixed valid and
  failing inputs.
- Unit tests in `src/font.rs` cover the glyph filters and the line grouping on
  synthetic blocks.
