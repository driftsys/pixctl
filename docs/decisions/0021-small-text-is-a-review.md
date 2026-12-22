# AD-0021 `check` asks for a review when some text is too small

## Context

`check` compared only the median size of the text lines with the 11 px limit. An
image with 2 lines of 9 px above 4 lines of 16 px passed
([pixctl#19](https://github.com/driftsys/pixctl/issues/19)).

## Options

For the size to compare:

- A low percentile of the line heights, without a relation to the median.
  Rejected: a line of lowercase letters without ascenders measures about 0.73 of
  its real size, so it can read below 11 px in an image with one larger size.
- Lines at most 0.7 times as high as the median line. Rejected: in whole pixel
  rows, a line without ascenders can be 6 of 9 or 7 of 10, so 25 of 767 images
  with one text size were reported.
- Lines at most 0.65 times as high as the median line, which hold at least 5 %
  of the glyphs.

For the result:

- FAIL. Rejected: the small lines can be marks or parts of a picture, and their
  size comes from few glyphs.
- REVIEW.

## Decision

`min-font-size` returns REVIEW when the median size passes and text at most 0.65
times as high, with at least 5 % of the glyphs, displays below 11 px. A median
size below the limit stays a FAIL. `--font-px` turns this rule off, because the
user then states the size.

## Consequences

- On 126 rendered images that mix a size below 11 px with a larger one and
  passed before, 77 now get REVIEW. None of 767 rendered images with one text
  size does, and each of these has one to three lines without ascenders.
- Sizes that are close, such as 10 and 12 px, still pass.
- On a private folder of 1,934 decodable images, 689 images passed before, 70 of
  them as icons. 43 of the 689 now get REVIEW, and these 43 fail with
  `--strict`.
- `inspect` and `fit` do not change. They use the median size, so `fit` does not
  enlarge an image because of its smaller text. The JSON output has no new
  field.

Satisfies: [AD-0001](0001-font-estimate-heuristic.md)
