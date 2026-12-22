# AD-0019 Only lines of two or more glyphs are text

## Context

With the line grouping of [AD-0018](0018-line-grouping-filter-then-region.md), a
noise image (seed 2, 400 × 300) got high confidence for every height ratio
tried, because most of its lines held one glyph. Markers beside the text, each
alone on its line, also set the median line height and gave confident estimates
that were several pixels wrong.

## Options

- Keep the confidence rule and tune the height ratio until the noise image gets
  low confidence. Rejected: the threshold would be fitted to one noise image.
- Count only lines of two or more glyphs for the confidence, and still measure
  the size over all lines. Rejected: markers then change the size while the
  confidence ignores them.
- Drop the lines of one glyph before both the size and the confidence.

## Decision

A text line has two or more glyphs. When an image has at least one text line,
the lines of one glyph are dropped, and both the size and the confidence use the
text lines only. An image with only lines of one glyph gets a size with low
confidence.

Black-and-white speckle noise also forms lines of two or more glyphs. It is
rejected by a separate rule: high confidence needs at least `MIN_GLYPH_SHARE`
(0.3) of all components to pass the glyph filters.

## Consequences

Text made of isolated single glyphs gets low confidence. The full rule is in
[design/inspect.md](../design/inspect.md).

Satisfies: [AD-0001](0001-font-estimate-heuristic.md)
