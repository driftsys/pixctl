# AD-0019 Confidence counts only lines of two or more glyphs

## Context

With the line grouping of [AD-0018](0018-line-grouping-filter-then-region.md), a
noise image (seed 2, 400 × 300) got high confidence for every height ratio
tried, because most of its lines held one glyph.

## Options

- Keep the confidence rule and tune the height ratio until that image gets low
  confidence. Rejected: the threshold would be fitted to one noise image.
- Count only lines of two or more glyphs, and require a minimum share of the
  glyphs to be in such lines.

## Decision

The minimum line count and glyph count apply to lines of two or more glyphs
only. The glyphs in those lines must be at least `MIN_TEXT_SHARE` (0.5) of the
glyphs in all remaining lines.

## Consequences

Text made of isolated single glyphs gets low confidence. The full rule is in
[design/inspect.md](../design/inspect.md).

Satisfies: [AD-0001](0001-font-estimate-heuristic.md)
