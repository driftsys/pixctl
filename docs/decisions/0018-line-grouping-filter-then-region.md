# AD-0018 Line grouping: filter components, then group by region

## Context

The estimate is the median height of the text lines. Box borders and
neighbouring text lines were merged into one line, which caused large errors
with high confidence and many low-confidence results on diagrams.

## Options

- Filter the components, then group them by region.
- Split tall lines at empty rows after grouping. Rejected: a border that spans
  the full height leaves no empty row to split at.
- Use only a stricter overlap rule. Rejected: it stops lines from chaining but
  does not remove borders.

## Decision

`font.rs` removes non-text components first (thin outlines by fill, tall ones by
a multiple of the median height). It then groups the rest by vertical overlap
with the core band of a line and by horizontal gap. No threshold is tuned to one
corpus image.

## Consequences

- On the diagram corpus (288 images), confident results went from 36 to 259,
  confidently wrong ones from 2 of 36 to 4 of 259 (1.5 %), and the p95 error
  from 146.1 px to 1.6 px.
- The grouping has more thresholds to justify. A change to the grouping requires
  a new check of their values.
- The algorithm is described in [design/inspect.md](../design/inspect.md).

Satisfies: [AD-0001](0001-font-estimate-heuristic.md)
