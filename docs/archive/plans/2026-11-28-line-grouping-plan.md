# Line Grouping Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use
> superpowers:subagent-driven-development (recommended) or
> superpowers:executing-plans to implement this plan task-by-task. Steps use
> checkbox (`- [ ]`) syntax for tracking.

**Goal:** Stop `font::estimate` from merging box outlines and neighbouring text
into one text line.

**Architecture:** Two changes in `src/font.rs`. `glyph_spans` drops sparse
components (outlines) and components much taller than the median glyph.
`group_lines` joins a glyph to a line only on strong vertical overlap and a
small horizontal gap, so a line has a horizontal extent too.

**Tech Stack:** Rust 2021, `image`, `imageproc`.

**Spec:** `docs/superpowers/specs/2026-11-28-line-grouping-design.md`

## Global Constraints

- No change to the confidence rules (`MIN_LINES`, `MIN_GLYPHS`, `MAX_CV`).
- No change to `K = 1.045`.
- No new dependencies; no C dependencies (musl release build).
- Every new threshold is a `pub const` with a doc comment that justifies its
  value, in the style of `K`.
- Round threshold values; never tuned to one corpus image.
- `just eval` prints totals only. Never commit private survey output.
- Conventional Commits, scope `inspect`. Run `just build` before each commit.

## Review Focus

1. Text inside a filled (not outlined) box — the box is the background of the
   text after Otsu, or a large solid component; text must still be found. Test
   in Task 1.
2. Very short lines (one or two glyphs, for example "OK") — the horizontal gap
   rule must not reject a lone glyph as a line. Test in Task 2.
3. Letters with descenders and ascenders on one line ("Typography") — the
   overlap fraction must keep `y` and `T` on one line. Test in Task 2.
4. An image whose only components are outlines — no panic, `px: None`. Test in
   Task 1.
5. Wide word spacing (gap of about 2 glyph heights) stays one line. Test in
   Task 2.

---

### Task 1: Fill and height filters in `glyph_spans`

**Files:**

- Modify: `src/font.rs` (`glyph_spans`, new constants, tests)

**Interfaces:**

- Produces: `struct Glyph { left: u32, right: u32, top: u32, bottom: u32 }`
  (replaces `Span` as the output of `glyph_spans`;
  `fn glyph_spans(img:
  &GrayImage) -> Vec<Glyph>`). `pub const MIN_FILL: f32`
  and `pub const MAX_HEIGHT_RATIO: f32`.

- [ ] **Step 1: Record the baseline.** Run
      `just eval tests/fixtures/diagrams tests/fixtures/diagrams/manifest.toml`
      and save the totals in the task report. Expected: confident 36 of 288,
      confidently wrong 2 of 36, p95 146.1 px.

- [ ] **Step 2: Write the failing tests** in `src/font.rs` tests:

  - `outline_is_not_a_glyph`: a 1 px rectangle outline 80 x 60 around a
    `grid`-like block of 3 rows x 7 glyphs; assert
    `(est.lines, est.glyphs) == (3, 21)` and the estimate equals the one for the
    same grid with no outline.
  - `only_outlines_give_no_line`: two outlines only; assert `est.px == None` and
    `est.lines == 0`.
  - `tall_component_is_dropped`: `grid(3, 7)` plus one solid 6 x 60 bar; assert
    `est.glyphs == 21` and `est.lines == 3`.
  - `text_in_filled_box`: white text (holes) in a black 100 x 80 box; assert
    `est.lines == 3` (the existing Otsu inversion makes the white text the
    minority class).

- [ ] **Step 3: Run** `cargo test --lib font` — expected: the first three FAIL.

- [ ] **Step 4: Implement.** Keep the area per component. Reject a component
      when `area / (w * h) < MIN_FILL`. After the existing filters, compute the
      median glyph height and reject glyphs taller than
      `MAX_HEIGHT_RATIO * median`. Start values: `MIN_FILL = 0.15`,
      `MAX_HEIGHT_RATIO = 2.5`; justify the final values in the doc comments
      (glyph fill of DejaVu/Liberation/Noto at 8–24 px versus a 1 px outline
      around a 3-line block). Update `glyph_filters` only where the fill rule
      changes a case, and say why in the report.

- [ ] **Step 5: Run** `just build` — expected: all PASS.

- [ ] **Step 6: Measure** with the Step 1 command; put both totals in the
      report.

- [ ] **Step 7: Commit**
      `fix(inspect): drop outlines and tall components from the glyphs`.

### Task 2: Local line grouping in `group_lines`

**Files:**

- Modify: `src/font.rs` (`group_lines`, new constants, tests)

**Interfaces:**

- Consumes: `Glyph` and `glyph_spans` from Task 1.
- Produces: `fn group_lines(glyphs: &[Glyph]) -> Vec<Glyph>` (a line is a
  `Glyph`-shaped box). `pub const MIN_OVERLAP: f32`, `pub const MAX_GAP:
  f32`.

- [ ] **Step 1: Write the failing tests:**

  - `offset_columns_stay_separate`: two columns of 3 lines each (6 x 10 px
    glyphs, 7 per line), left column at x 4, right column at x 200, right column
    shifted down 6 px; assert `est.lines == 6` and `est.px` within 1 px of
    `10.0 * K`.
  - `descenders_share_a_line`: glyphs of heights 10, 13 (top +0, descender) and
    13 (top −3, ascender) side by side; assert `est.lines == 1`.
  - `wide_word_gap_is_one_line`: 7 glyphs, gap of 20 px (2 heights) between
    glyph 3 and 4; assert `est.lines == 1`.
  - `single_glyph_is_a_line`: one 6 x 10 glyph; assert `est.lines == 1`.
  - Change `touching_glyphs_share_a_line` to
    `touching_glyphs_are_separate_lines`: a 1-row overlap is below
    `MIN_OVERLAP`, so assert `est.lines == 2`. (The spec said existing tests
    stay unchanged; this one contradicts the chosen overlap rule. Flag it in the
    report.)

- [ ] **Step 2: Run** `cargo test --lib font` — expected:
      `offset_columns_stay_separate` and the changed test FAIL.

- [ ] **Step 3: Implement.** Sort glyphs by `left`. For each glyph, join the
      first existing line whose vertical overlap is at least
      `MIN_OVERLAP * min(glyph height, line height)` and whose horizontal gap
      (`glyph.left - line.right`) is at most `MAX_GAP * glyph height`; extend
      that line's box. Otherwise start a new line. Start values:
      `MIN_OVERLAP = 0.5`, `MAX_GAP = 3.0`; justify the final values.

- [ ] **Step 4: Run** `just build` — expected: all PASS, including
      `tests/font_accuracy.rs` and `tests/diagram_corpus.rs`.

- [ ] **Step 5: Measure** with the Task 1 Step 1 command; report the totals and
      the count of images whose median line height is 4 or more times the
      labelled size.

- [ ] **Step 6: Commit**
      `fix(inspect): group glyphs into lines by overlap and distance`.

### Task 3: Record the result

**Files:**

- Modify: `docs/wip/2026-11-28-confidence-handoff.md` (state and findings)

- [ ] **Step 1:** Run the corpus eval once more on the final branch.
- [ ] **Step 2:** Update the handoff: new corpus totals before and after, item 1
      marked done, the threshold values chosen.
- [ ] **Step 3:** Ask the user before running the private survey (`features/` in
      the sts-s29 checkout); report totals only.
