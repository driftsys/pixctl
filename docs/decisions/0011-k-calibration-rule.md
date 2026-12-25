# AD-0011 Measured height and calibration rule for `K`

## Context

The estimate is a height measured on the text lines × `K`. The first version
measured the whole line box, from the highest top to the lowest bottom, with
`K = 1.045`. The box height depends on whether the line has a descender. Once
the line grouping of [AD-0018](0018-line-grouping-filter-then-region.md) kept
labels apart, real 12 px dialogs read 10.4 px with high confidence, so `check`
failed readable text. No single `K` fits lines with and without descenders.

## Options

For the measured height:

- The line box (rejected: see the context).
- The ascent, from the baseline to the highest glyph top.

For `K`:

- `K` from the median ratio of the height to the em size (rejected: with the
  line box it failed the ±1.5 px acceptance on some fixtures).
- `K` from the interval of values that meets the acceptance.

For blurred text, which can read too large:

- Subtract a constant from the height (rejected: where letters stay separate,
  the difference between sharp and blurred text is at most one pixel row with a
  median of zero, and the constant makes sharp text fail wrongly).
- No correction.

## Decision

The measured height of a line is its ascent: the lower median of the bottom rows
of its glyphs, minus the highest top row, plus one. The estimate is the median
ascent of the text lines × `K`. The variation of the ascents is what the
confidence rule tests.

`K` is the midpoint of the interval of `K` values that keeps every calibration
fixture (the text of a known size that the tests render) within ±1.5 px of its
em size, rounded to 3 decimals. On these fixtures (DejaVu, Liberation and Noto
Sans; 11, 14, 20 and 24 px; normal and inverted) the interval is 1.3214–1.3421,
so `K = 1.332`. The calibration table is kept in the `K` doc comment in
[`src/font.rs`](../../src/font.rs).

## Consequences

- On four real Windows dialogs with 12 px text, all four read 12.0 px. The line
  box gave 10.4 px on two of them.
- One pixel row is 1.332 px. In the three fixture faces, text of exactly 11 px
  measures 8 to 9 rows, so it can pass or fail the 11 px limit.
- `K` assumes a font whose ascenders are about 0.75 em high. Fonts with shorter
  ascenders, such as Courier New, Calibri or Consolas, read too small: Courier
  New by about 20 % in normal sentences.
- On [20 screenshots](../../tests/fixtures/screenshots/README.md) with exact
  sizes from Edge on Windows, Segoe UI, Tahoma, Verdana and Arial read at most
  0.7 px wrong. Consolas reads up to 1.3 px too small, and Calibri 0.7 to 3.0 px
  too small. So readable Calibri text of 11 and 12 px, and one of two Consolas
  images of 12 px, read below the 11 px limit. Without Calibri, `K` values from
  1.313 to 1.392 keep every estimate within ±1.5 px, which includes 1.332. With
  Calibri, no `K` does.
- No `K` corrects this, because the image does not show which font it has:
  Calibri of 11 px has the same x-height and ascent in pixel rows as Segoe UI of
  9 px, and Calibri of 12 px has the ascent of many images of 10 px in the
  diagram corpus. A larger `K`, or a review for readings just below the limit,
  would accept such small text too. A wrong failure is visible, and `--font-px`
  corrects it; a wrong pass is not visible.
- A line with no capital, ascender or digit has only its x-height above the
  baseline. When most lines are like that, the text reads too small: about 20 to
  30 % in the three fixture faces and up to about 40 % in Courier New. The line
  box was worse for such lines without descenders (34 to 43 % small) and
  slightly better for those with descenders (15 to 22 % small).
- One pixel row of a 14 px text becomes 1.5 rows when the image is enlarged by
  1.5, so the accuracy test allows ±2.25 px for that image. It reads 22.6 px for
  21 px (21.9 px with the line box).
- Chinese and Japanese text reads too large, because its glyphs fill the em.
- In strongly reduced images, letters can merge into one component. Such text of
  about 6 to 8 px can read 2 to 3 px too large.
- `K` is fitted to three synthetic faces. `just eval` measures the `K` interval
  on a private folder ([AD-0017](0017-eval-is-a-private-cargo-example.md)).

Satisfies: [AD-0001](0001-font-estimate-heuristic.md)
