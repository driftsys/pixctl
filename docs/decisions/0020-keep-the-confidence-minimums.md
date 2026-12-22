# AD-0020 Keep the limits for short text and mixed text sizes

## Context

High confidence needs at least 3 text lines, 20 glyphs and similar line heights
([design/inspect.md](../design/inspect.md)). Images with less text, or with text
sizes that bring the variation of the line heights to `MAX_CV` (0.35) or more,
get low confidence, so `check` asks for a review.
[pixctl#16](https://github.com/driftsys/pixctl/issues/16) proposed to accept
both.

Measured on a private folder of 1,934 decodable images, 1,363 have high
confidence. 326 fail only the line or glyph minimum, and 61 fail only the
variation limit.

## Options

For mixed text sizes:

- Accept an image when at least 60 % of the lines are within 15 % of the median,
  or within one pixel row. Rejected: it accepts 2 of the 61 images, and it gives
  high confidence to the size of the dots in a dense dot grid beside text.
- Keep low confidence.

For short text, 19 combinations of lower minimums were measured on rendered
labels, on random crops of the diagram corpus and on images without text. A size
is wrong when the error is more than 2 px. Three of them:

| Rule                                                       | Two-line labels wrong | Crops wrong  | Private images gained |
| ---------------------------------------------------------- | --------------------- | ------------ | --------------------- |
| 1 line, 10 glyphs                                          | 104 of 503            | 307 of 1,387 | 30                    |
| 2 lines, 15 glyphs, variation below 0.2                    | 60 of 239             | 53 of 490    | 13                    |
| 3 lines, 12 glyphs, variation below 0.2, glyph share ≥ 0.6 | none accepted         | 9 of 215     | 3                     |

- Lower the minimums. Rejected: every rule either gains few images or gives many
  wrong sizes. A local text recognizer finds no text in 267 of the 501 images
  above icon size that have low confidence or no estimate, so most of them need
  no font size.
- Keep the minimums.

## Decision

Keep `MIN_LINES`, `MIN_GLYPHS` and `MAX_CV` as they are. Short text, and mixed
text sizes with a variation of `MAX_CV` or more, keep low confidence.

## Consequences

- `check` returns REVIEW for these images. `--font-px` gives the size when it is
  known.
- One median size does not describe an image with several text sizes, so a
  review is the safe result there. Mixed sizes with a lower variation still get
  high confidence, for example when most lines have the same size: 2 lines of 9
  px above 4 lines of 16 px read 16 px.
  [AD-0021](0021-small-text-is-a-review.md) makes `check` return REVIEW for a
  part of them, when the smaller text is clearly smaller and displays below 11
  px.

Satisfies: [AD-0001](0001-font-estimate-heuristic.md)
