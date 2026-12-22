# AD-0018 Line grouping: filter components, then group by region

## Context

The estimate is a median height measured on the text lines. Box borders and
neighbouring text lines were merged into one line, which caused large errors
with high confidence and many low-confidence results on diagrams.

## Options

- Filter the components, then group them by region.
- Split tall lines at empty rows after grouping. Rejected: a border that spans
  the full height leaves no empty row to split at.
- Use only a stricter overlap rule. Rejected: it stops lines from chaining but
  does not remove borders.

## Decision

`font.rs` removes non-text components first: large thin outlines by their fill,
and tall components by a multiple of the median height. It then groups the rest
by vertical overlap with the core band of a line and by horizontal gap. No
threshold is tuned to one corpus image.

The median height is weighted by the glyph heights. With a plain median, a grid
of small dots beside the text removed the text itself. A grid whose summed dot
heights exceed those of the text still removes every glyph taller than
`MAX_HEIGHT_RATIO` × the dot height.

## Consequences

- On the diagram corpus (288 images), confident results went from 36 to 261,
  confidently wrong ones from 2 of 36 to 2 of 261 (0.8 %), and the p95 error
  from 146.1 px to 1.4 px.
- Small outlines and icons pass the filters. Beside the text, they join its line
  and can set its height. This was already so before the change.
- The grouping has more thresholds to justify. A change to the grouping requires
  a new check of their values.
- The algorithm is described in [design/inspect.md](../design/inspect.md).

Satisfies: [AD-0001](0001-font-estimate-heuristic.md)
