//! Estimates the font size of the text in a raster image.
//!
//! The estimate is the median ascent of the text lines (lines of two or more
//! glyphs), scaled by [`K`]. The ascent is the height from the baseline to the
//! highest glyph top.

use image::{GrayImage, Luma};
use imageproc::region_labelling::{connected_components, Connectivity};
use serde::Serialize;

/// Ratio of the CSS em size to the median ascent of the text lines.
///
/// Calibrated on rendered pangram fixtures (6 lines, normal and inverted).
/// Median ascent in pixel rows by em size:
///
/// | face       | 11 px | 14 px | 20 px | 24 px |
/// |------------|-------|-------|-------|-------|
/// | DejaVu     | 8.5   | 11    | 16    | 19    |
/// | Liberation | 8     | 10.5  | 14    | 18    |
/// | Noto       | 9     | 11    | 16    | 19    |
///
/// Rule: `K` is the midpoint of the interval of `K` values that keeps every
/// one of these fixtures within 1.5 px of its em size, rounded to 3
/// decimals. The lower bound is 18.5 / 14 = 1.3214 (Liberation at 20 px).
/// The upper bound is 25.5 / 19 = 1.3421 (DejaVu and Noto at 24 px). The
/// midpoint is 1.3318.
pub const K: f32 = 1.332;
/// Fewest text lines needed for a high-confidence estimate. A text line has
/// two or more glyphs: a glyph alone on its line is a mark, not text.
pub const MIN_LINES: usize = 3;
/// Fewest glyphs in the text lines needed for a high-confidence estimate.
pub const MIN_GLYPHS: usize = 20;
/// Smallest share of the components that pass the size, aspect and fill
/// filters, needed for a high-confidence estimate. Speckle noise consists
/// mostly of specks that are too small to be glyphs.
///
/// Measured on the diagram corpus (288 images) and on 330 black-and-white
/// speckle images (2 to 40 % black):
///
/// | value | corpus confident | confidently wrong | confident speckle images |
/// |-------|------------------|-------------------|--------------------------|
/// | 0.2   | 261              | 2                 | 6                        |
/// | 0.3   | 261              | 2                 | 0                        |
/// | 0.4   | 258              | 2                 | 0                        |
pub const MIN_GLYPH_SHARE: f32 = 0.3;
/// Coefficient of variation of the line ascents that a high-confidence
/// estimate must stay below.
pub const MAX_CV: f32 = 0.35;
/// Largest ascent of a line of small text, as a multiple of the median ascent.
/// A line without capitals, ascenders and digits is about 0.73 as high as the
/// other lines of the same size. In whole pixel rows that can be 6 of 9, 7 of
/// 10 or 8 of 12, so the limit is below 0.66.
///
/// Measured on rendered images that pass on their median size: 125 that mix a
/// size below 11 px with a larger one, and 766 with one size of 11 to 24 px
/// and one to three lines of lowercase letters without ascenders:
///
/// | value | small text found | one size, wrongly reported |
/// |-------|------------------|----------------------------|
/// | 0.6   | 65               | 0                          |
/// | 0.65  | 76               | 0                          |
/// | 0.7   | 94               | 25                         |
/// | 0.75  | 102              | 56                         |
/// | 0.8   | 114              | 148                        |
pub const MAX_SMALL_RATIO: f32 = 0.65;
/// Smallest share of the glyphs, in percent, that small text must hold.
pub const MIN_SMALL_PERCENT: usize = 5;
/// Smallest fill of a glyph-like component: component pixels divided by the
/// pixels of its bounding box. A box outline is a thin ring. For a 1 px line
/// its fill is (2w + 2h - 4) / (w * h): 0.265 for 14 x 14 and 0.19 for
/// 20 x 20, so both pass this filter. A square outline needs a side of 26 px
/// or more to fall below 0.15. Smaller outlines are not rejected by fill.
/// Glyph strokes fill a larger share of their box. The value was checked only
/// on the diagram corpus (Noto Sans, labels from 6 to 20 px), not derived from
/// per-glyph fill measurements.
pub const MIN_FILL: f32 = 0.15;
/// Largest glyph height as a multiple of the height-weighted median glyph
/// height: the height at which the glyphs up to it make up half of the summed
/// heights. A component taller than this is a bar, a frame or a merged shape.
/// The weight keeps small marks from setting a limit that removes the text, as
/// long as their summed heights are below those of the text.
///
/// Measured on the diagram corpus (288 images) and on 72 images of text beside
/// a grid of 4 x 4 px dots:
///
/// | ratio | corpus confident | confidently wrong | wrong beside a dot grid |
/// |-------|------------------|-------------------|-------------------------|
/// | 2.0   | 261              | 1                 | 9                       |
/// | 2.5   | 261              | 2                 | 0                       |
/// | 3.0   | 261              | 3                 | 0                       |
/// | 4.0   | 260              | 3                 | 0                       |
pub const MAX_HEIGHT_RATIO: f32 = 2.5;
/// Smallest overlap of a glyph with the core band of a line, as a share of
/// the shorter of the two. Glyphs of one line share most of their rows. A
/// neighbouring line, or a column that is offset down, shares less.
///
/// Measured on the diagram corpus (288 images):
///
/// | value | confident | confidently wrong | failing unit tests |
/// |-------|-----------|-------------------|--------------------|
/// | 0.3   | 261       | 2                 | `stepped_boxes_do_not_chain_into_one_tall_line`, `offset_columns_stay_separate` |
/// | 0.5   | 261       | 2                 | none |
/// | 0.7   | 261       | 2                 | `split_lines_are_merged`, `merged_lines_keep_the_bottom_of_each_glyph` |
///
/// 0.3 joins glyphs that belong to different lines. 0.7 leaves a line split
/// when its glyphs have very different heights.
pub const MIN_OVERLAP: f32 = 0.5;
/// Largest horizontal gap between a glyph and a line, as a multiple of the
/// larger core height of the two. The glyph height alone split a line at a
/// word gap before a short glyph such as a dot (Noto 11 px). A farther glyph
/// belongs to another column.
///
/// Measured on the diagram corpus (288 images):
///
/// | value | confident | confidently wrong | failing tests |
/// |-------|-----------|-------------------|---------------|
/// | 2.0   | 260       | 2                 | `wide_word_gap_is_one_line`, `merged_lines_keep_the_bottom_of_each_glyph` |
/// | 3.0   | 261       | 2                 | none |
/// | 4.0   | 261       | 2                 | `gap_above_the_limit_is_two_lines`, `marks_beside_the_text_do_not_change_the_size`, `many_separate_lines_finish_in_bounded_time` |
///
/// 2.0 splits a line at a wide word gap. 4.0 joins marks to text
/// that is far away.
pub const MAX_GAP: f32 = 3.0;
/// Most merge passes of the line grouping. The corpus needs 2: one that merges
/// and one that finds nothing left to merge.
pub const MAX_PASSES: usize = 8;

/// How much the estimate can be trusted.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Confidence {
    High,
    Low,
}

/// The font size that may drive a decision: the estimate when its confidence
/// is high, else `None`. A low-confidence estimate is never used.
pub fn usable_px(px: Option<f32>, confidence: Confidence) -> Option<f32> {
    match confidence {
        Confidence::High => px,
        Confidence::Low => None,
    }
}

/// Result of [`estimate`].
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct FontEstimate {
    /// Estimated em size in pixels, or `None` when no glyph was found.
    pub px: Option<f32>,
    pub confidence: Confidence,
    /// Number of text lines. When no line has two or more glyphs, the number of
    /// lines of one glyph.
    pub lines: usize,
    /// Number of glyphs in those lines.
    pub glyphs: usize,
    /// Size of the text that is clearly smaller than `px`, when it holds at
    /// least `MIN_SMALL_PERCENT` of the glyphs. That share of the glyphs is in
    /// lines of this size or smaller.
    pub small_px: Option<f32>,
}

/// Bounding box of a glyph-like component: first and last column and row,
/// inclusive.
#[derive(Clone, Copy)]
struct Glyph {
    left: u32,
    right: u32,
    top: u32,
    bottom: u32,
}

impl Glyph {
    fn height(&self) -> u32 {
        self.bottom - self.top + 1
    }
}

/// Estimates the font size of the text in `img`.
pub fn estimate(img: &GrayImage) -> FontEstimate {
    let Glyphs { boxes, share } = glyph_spans(img);
    let lines = group_lines(&boxes);
    let glyph_count: usize = lines.iter().map(|l| l.glyphs).sum();
    let mut ascents: Vec<f32> = lines.iter().map(|l| l.ascent() as f32).collect();
    let Some(median) = median(&mut ascents) else {
        return FontEstimate {
            px: None,
            confidence: Confidence::Low,
            lines: 0,
            glyphs: 0,
            small_px: None,
        };
    };
    let confident = lines.iter().all(|l| l.glyphs >= 2)
        && lines.len() >= MIN_LINES
        && glyph_count >= MIN_GLYPHS
        && share >= MIN_GLYPH_SHARE
        && coefficient_of_variation(&ascents) < MAX_CV;
    FontEstimate {
        px: Some(median * K),
        confidence: if confident {
            Confidence::High
        } else {
            Confidence::Low
        },
        lines: lines.len(),
        glyphs: glyph_count,
        small_px: small_ascent(&lines, glyph_count)
            .filter(|&a| a <= MAX_SMALL_RATIO * median)
            .map(|a| a * K),
    }
}

/// The ascent at which the lines, from the smallest up, hold
/// `MIN_SMALL_PERCENT` of the glyphs.
fn small_ascent(lines: &[Line], glyph_count: usize) -> Option<f32> {
    let mut sizes: Vec<_> = lines.iter().map(|l| (l.ascent(), l.glyphs)).collect();
    sizes.sort_unstable();
    let mut sum = 0;
    sizes.into_iter().find_map(|(ascent, glyphs)| {
        sum += glyphs;
        (sum * 100 >= glyph_count * MIN_SMALL_PERCENT).then_some(ascent as f32)
    })
}

/// Glyph-like components of an image.
struct Glyphs {
    boxes: Vec<Glyph>,
    /// Share of all components that pass the size, aspect and fill filters.
    share: f32,
}

/// Binarises `img` with Otsu's threshold and returns the glyph-like
/// 8-connected components of the minority class, after the fill and
/// height filters.
fn glyph_spans(img: &GrayImage) -> Glyphs {
    let level = otsu_level(img);
    let above = img.pixels().filter(|p| p.0[0] > level).count();
    // The majority class is the background.
    let dark_text = above * 2 >= img.pixels().len();
    let binary = GrayImage::from_fn(img.width(), img.height(), |x, y| {
        let is_above = img.get_pixel(x, y).0[0] > level;
        Luma([if is_above != dark_text { 255 } else { 0 }])
    });
    let labels = connected_components(&binary, Connectivity::Eight, Luma([0u8]));

    // Per label: min x, min y, max x, max y, area.
    let mut boxes: Vec<(u32, u32, u32, u32, u32)> = Vec::new();
    for (x, y, label) in labels.enumerate_pixels() {
        let id = label.0[0] as usize;
        if id == 0 {
            continue;
        }
        if boxes.len() < id {
            boxes.resize(id, (u32::MAX, u32::MAX, 0, 0, 0));
        }
        let b = &mut boxes[id - 1];
        b.0 = b.0.min(x);
        b.1 = b.1.min(y);
        b.2 = b.2.max(x);
        b.3 = b.3.max(y);
        b.4 += 1;
    }
    let components = boxes.len();
    let mut glyphs: Vec<Glyph> = boxes
        .into_iter()
        .filter(|b| b.4 >= 6)
        .filter_map(|(x0, y0, x1, y1, area)| {
            let w = (x1 - x0 + 1) as f32;
            let h = y1 - y0 + 1;
            let aspect = w / h as f32;
            let fill = area as f32 / (w * h as f32);
            ((4..=200).contains(&h) && (0.1..=3.0).contains(&aspect) && fill >= MIN_FILL).then_some(
                Glyph {
                    left: x0,
                    right: x1,
                    top: y0,
                    bottom: y1,
                },
            )
        })
        .collect();
    let share = glyphs.len() as f32 / components.max(1) as f32;
    if let Some(median) = weighted_median_height(&glyphs) {
        glyphs.retain(|g| g.height() as f32 <= MAX_HEIGHT_RATIO * median as f32);
    }
    Glyphs {
        boxes: glyphs,
        share,
    }
}

/// Median glyph height, each glyph weighted by its height.
fn weighted_median_height(glyphs: &[Glyph]) -> Option<u32> {
    let mut heights: Vec<u32> = glyphs.iter().map(Glyph::height).collect();
    heights.sort_unstable();
    let total: u64 = heights.iter().map(|&h| u64::from(h)).sum();
    let mut sum = 0;
    heights.into_iter().find(|&h| {
        sum += u64::from(h);
        sum * 2 >= total
    })
}

/// A text line under construction: its bounding box, its glyph count, the
/// bottom rows of its glyphs and its core band. The core band runs from the mean top row to the mean bottom row
/// of its glyphs. The box grows with every ascender or descender and with
/// every glyph that sits a little lower than the previous one, so the grouping
/// compares glyphs with the core band and not with the box.
struct Line {
    bbox: Glyph,
    glyphs: usize,
    core_top: f32,
    core_bottom: f32,
    /// Bottom row of each glyph.
    bottoms: Vec<u32>,
}

impl Line {
    fn new(g: Glyph) -> Self {
        Line {
            bbox: g,
            glyphs: 1,
            core_top: g.top as f32,
            core_bottom: g.bottom as f32,
            bottoms: vec![g.bottom],
        }
    }

    /// Rows from the baseline to the highest glyph top. The baseline is the
    /// lower median of the glyph bottoms, so a line may have descenders on up
    /// to half of its glyphs, or none, without a change of its ascent.
    fn ascent(&self) -> u32 {
        let mut bottoms = self.bottoms.clone();
        bottoms.sort_unstable();
        bottoms[(bottoms.len() - 1) / 2] - self.bbox.top + 1
    }

    fn core_height(&self) -> f32 {
        self.core_bottom - self.core_top + 1.0
    }

    /// Whether `other` joins this line: enough overlap of the core bands and a
    /// small enough gap to the right edge of this line.
    fn accepts(&self, other: &Line) -> bool {
        let shorter = self.core_height().min(other.core_height());
        let taller = self.core_height().max(other.core_height());
        let overlap =
            self.core_bottom.min(other.core_bottom) - self.core_top.max(other.core_top) + 1.0;
        let gap = other.bbox.left as i64 - self.bbox.right as i64;
        overlap >= MIN_OVERLAP * shorter && gap as f32 <= MAX_GAP * taller
    }

    fn absorb(&mut self, other: Line) {
        let (a, b) = (&mut self.bbox, other.bbox);
        a.left = a.left.min(b.left);
        a.right = a.right.max(b.right);
        a.top = a.top.min(b.top);
        a.bottom = a.bottom.max(b.bottom);
        let (n, m) = (self.glyphs as f32, other.glyphs as f32);
        self.core_top = (self.core_top * n + other.core_top * m) / (n + m);
        self.core_bottom = (self.core_bottom * n + other.core_bottom * m) / (n + m);
        self.glyphs += other.glyphs;
        self.bottoms.extend(other.bottoms);
    }
}

/// One pass over `lines` in order of their left edge: each line joins one
/// earlier line that accepts it, or starts a new line. When several earlier
/// lines accept it, the one chosen depends on the order of the search window,
/// which `swap_remove` reorders. A line whose right edge is more than
/// `reach` columns left of the current one cannot accept it or any later one,
/// so it leaves the search. That keeps the search to the lines in a window
/// of `reach` columns.
fn sweep(mut lines: Vec<Line>, reach: i64) -> Vec<Line> {
    lines.sort_by_key(|l| l.bbox.left);
    let mut done: Vec<Line> = Vec::new();
    let mut active: Vec<Line> = Vec::new();
    for line in lines {
        let left = line.bbox.left as i64;
        let mut i = 0;
        while i < active.len() {
            if active[i].bbox.right as i64 + reach < left {
                done.push(active.swap_remove(i));
            } else {
                i += 1;
            }
        }
        match active.iter_mut().find(|a| a.accepts(&line)) {
            Some(a) => a.absorb(line),
            None => active.push(line),
        }
    }
    done.extend(active);
    done
}

/// Groups glyphs into text lines. A glyph joins a line when its rows overlap
/// the core band of the line by at least [`MIN_OVERLAP`] of the shorter of the
/// two, and when it lies at most [`MAX_GAP`] core heights to the right of the
/// line (the larger core height of the two). When several lines qualify, any
/// one of them may be chosen. Otherwise the glyph starts a new line. Lines
/// that meet the same rules are then merged, because a glyph that comes first
/// in left order can start a line that a later glyph links to another one.
/// The passes stop when one merges nothing or after [`MAX_PASSES`].
///
/// Lines of one glyph are dropped with their glyph when at least one line has
/// two or more: they are the dot of an "i", a punctuation mark or a marker, not
/// text. Each line is the bounding box of its glyphs.
///
/// Each pass either merges at least two lines or is the last one, so there
/// are at most as many passes as glyphs. The cap keeps the cost bounded on
/// images with many glyph-like components. The test
/// `many_separate_lines_finish_in_bounded_time` runs 100,000 components.
///
/// The search window of a pass is [`MAX_GAP`] times the largest core height.
/// A merge never makes a core height larger than the largest one before it,
/// so the window is exact.
fn group_lines(glyphs: &[Glyph]) -> Vec<Line> {
    let mut lines: Vec<Line> = glyphs.iter().map(|&g| Line::new(g)).collect();
    for _ in 0..MAX_PASSES {
        let tallest = lines.iter().map(Line::core_height).fold(0.0, f32::max);
        let reach = (MAX_GAP * tallest).ceil() as i64;
        let before = lines.len();
        lines = sweep(lines, reach);
        if lines.len() == before {
            break;
        }
    }
    if lines.iter().any(|l| l.glyphs >= 2) {
        lines.retain(|l| l.glyphs >= 2);
    }
    lines
}

/// Otsu threshold of `img`, with the same result as
/// `imageproc::contrast::otsu_level`: pixels above the level form one class.
fn otsu_level(img: &GrayImage) -> u8 {
    let mut hist = [0u64; 256];
    for p in img.pixels() {
        hist[p.0[0] as usize] += 1;
    }
    otsu_from_histogram(&hist)
}

/// Otsu threshold of a 256-bin histogram. Counts are `u64` and sums are
/// `f64`, so no image size overflows the computation.
fn otsu_from_histogram(hist: &[u64; 256]) -> u8 {
    let total: u64 = hist.iter().sum();
    let total_sum: f64 = hist
        .iter()
        .enumerate()
        .map(|(t, &h)| t as f64 * h as f64)
        .sum();
    let mut background_weight = 0u64;
    let mut background_sum = 0f64;
    let mut largest_variance = 0f64;
    let mut best = 0u8;
    for (t, &h) in hist.iter().enumerate() {
        background_weight += h;
        if background_weight == 0 {
            continue;
        }
        let foreground_weight = total - background_weight;
        if foreground_weight == 0 {
            break;
        }
        background_sum += t as f64 * h as f64;
        let background_mean = background_sum / background_weight as f64;
        let foreground_mean = (total_sum - background_sum) / foreground_weight as f64;
        let variance = background_weight as f64
            * foreground_weight as f64
            * (background_mean - foreground_mean).powi(2);
        if variance > largest_variance {
            largest_variance = variance;
            best = t as u8;
        }
    }
    best
}

fn median(values: &mut [f32]) -> Option<f32> {
    if values.is_empty() {
        return None;
    }
    values.sort_by(f32::total_cmp);
    let mid = values.len() / 2;
    Some(if values.len().is_multiple_of(2) {
        (values[mid - 1] + values[mid]) / 2.0
    } else {
        values[mid]
    })
}

fn coefficient_of_variation(values: &[f32]) -> f32 {
    let n = values.len() as f32;
    let mean = values.iter().sum::<f32>() / n;
    let variance = values.iter().map(|v| (v - mean).powi(2)).sum::<f32>() / n;
    variance.sqrt() / mean
}

#[cfg(test)]
mod tests {
    #[test]
    fn usable_px_drops_a_low_confidence_estimate() {
        assert_eq!(usable_px(Some(9.0), Confidence::High), Some(9.0));
        assert_eq!(usable_px(Some(9.0), Confidence::Low), None);
        assert_eq!(usable_px(None, Confidence::High), None);
    }

    use super::*;

    #[test]
    fn otsu_matches_imageproc_on_normal_images() {
        let bimodal = GrayImage::from_fn(97, 61, |x, y| {
            let dark = (x / 7 + y / 5) % 3 == 0;
            Luma([if dark {
                40 + (x % 9) as u8
            } else {
                210 - (y % 13) as u8
            }])
        });
        let gradient = GrayImage::from_fn(256, 3, |x, y| Luma([(x as u8).wrapping_add(y as u8)]));
        for img in [bimodal, gradient] {
            assert_eq!(otsu_level(&img), imageproc::contrast::otsu_level(&img));
        }
    }

    /// White image with black rectangles `(x, y, w, h)`.
    fn boxes(w: u32, h: u32, rects: &[(u32, u32, u32, u32)]) -> GrayImage {
        let mut img = GrayImage::from_pixel(w, h, Luma([255]));
        for &(x, y, rw, rh) in rects {
            for yy in y..y + rh {
                for xx in x..x + rw {
                    img.put_pixel(xx, yy, Luma([0]));
                }
            }
        }
        img
    }

    /// `rows` lines of `per_row` 6 x 10 px blocks.
    fn grid(rows: u32, per_row: u32) -> GrayImage {
        let rects: Vec<_> = (0..rows)
            .flat_map(|r| (0..per_row).map(move |c| (4 + c * 10, 4 + r * 20, 6, 10)))
            .collect();
        boxes(4 + per_row * 10 + 4, 4 + rows * 20 + 4, &rects)
    }

    #[test]
    fn fewer_than_20_glyphs_is_low() {
        let est = estimate(&grid(3, 6));
        assert_eq!((est.lines, est.glyphs), (3, 18));
        assert_eq!(est.confidence, Confidence::Low);
        let est = estimate(&grid(3, 7));
        assert_eq!((est.lines, est.glyphs), (3, 21));
        assert_eq!(est.confidence, Confidence::High);
    }

    #[test]
    fn three_lines_is_enough() {
        let est = estimate(&grid(2, 12));
        assert_eq!((est.lines, est.confidence), (2, Confidence::Low));
        let est = estimate(&grid(3, 12));
        assert_eq!((est.lines, est.confidence), (3, Confidence::High));
    }

    #[test]
    fn glyph_filters() {
        // Each case: one component that is (true) or is not (false) a glyph.
        for (rect, kept) in [
            ((10, 10, 6, 10), true),    // plain glyph
            ((10, 10, 2, 4), true),     // area 8, height 4
            ((10, 10, 1, 5), false),    // area 5
            ((10, 10, 3, 3), false),    // height 3
            ((10, 10, 21, 200), true),  // height 200
            ((10, 10, 21, 201), false), // height 201
            ((10, 10, 12, 4), true),    // aspect 3
            ((10, 10, 13, 4), false),   // aspect 3.25
            ((10, 10, 1, 10), true),    // aspect 0.1
            ((10, 10, 1, 11), false),   // aspect 0.09
        ] {
            let est = estimate(&boxes(60, 230, &[rect]));
            assert_eq!(est.glyphs, usize::from(kept), "{rect:?}");
        }
    }

    #[test]
    fn touching_glyphs_are_separate_lines() {
        // The second glyph starts on the last row of the first one. One shared
        // row is below MIN_OVERLAP of the shorter glyph, so these are two
        // lines.
        let est = estimate(&boxes(40, 40, &[(4, 4, 6, 10), (20, 13, 6, 10)]));
        assert_eq!((est.glyphs, est.lines), (2, 2));
    }

    #[test]
    fn offset_columns_stay_separate() {
        // Two columns of 3 lines, the right one 6 px lower and 25 px to the
        // right, which is within MAX_GAP. Only the vertical overlap (4 of 10
        // rows) keeps the lines apart.
        let mut img = grid_in(300, 100, 0, 0, 3, 7);
        for (x, y, p) in grid(3, 7).enumerate_pixels() {
            if p.0[0] == 0 {
                img.put_pixel(x + 90, y + 6, *p);
            }
        }
        let est = estimate(&img);
        assert_eq!(est.lines, 6);
        assert!((est.px.unwrap() - 10.0 * K).abs() <= 1.0, "{:?}", est.px);
    }

    #[test]
    fn descenders_share_a_line() {
        // Heights 10, 13 (descender) and 13 (ascender) side by side.
        let est = estimate(&boxes(
            40,
            40,
            &[(4, 10, 6, 10), (14, 10, 6, 13), (24, 7, 6, 13)],
        ));
        assert_eq!((est.glyphs, est.lines), (3, 1));
    }

    #[test]
    fn descenders_do_not_change_the_size() {
        // 3 lines of 7 glyphs, 10 px above the baseline. Up to 3 of the 7
        // glyphs reach 4 px below it.
        let est = |descenders: u32| {
            let rects: Vec<_> = (0..21)
                .map(|i| {
                    let h = if i % 7 < descenders { 14 } else { 10 };
                    (4 + i % 7 * 10, 4 + i / 7 * 25, 6, h)
                })
                .collect();
            estimate(&boxes(90, 90, &rects))
        };
        for descenders in 0..=3 {
            assert_eq!(est(descenders).px, Some(10.0 * K), "{descenders}");
        }
    }

    #[test]
    fn half_of_the_glyphs_may_have_a_descender() {
        // 2 of 4 glyphs per line: the baseline is the higher of the two middle
        // bottoms.
        let rects: Vec<_> = (0..12)
            .map(|i| (4 + i % 4 * 10, 4 + i / 4 * 25, 6, 10 + i % 2 * 4))
            .collect();
        assert_eq!(estimate(&boxes(60, 90, &rects)).px, Some(10.0 * K));
    }

    #[test]
    fn marks_at_the_top_do_not_lift_the_baseline() {
        // 5 glyphs of 10 px and 2 marks of 4 px at their top, such as quotes.
        let rects: Vec<_> = (0..21)
            .map(|i| {
                let h = if i % 7 < 5 { 10 } else { 4 };
                (4 + i % 7 * 10, 4 + i / 7 * 25, 4, h)
            })
            .collect();
        assert_eq!(estimate(&boxes(90, 90, &rects)).px, Some(10.0 * K));
    }

    #[test]
    fn merged_lines_keep_the_bottom_of_each_glyph() {
        // The first and the last glyph form one line, the others a second one
        // that merges with it. Each case has its own median
        // bottom: the ascents are 23 - 10 + 1 and 21 - 10 + 1.
        for (rects, ascent) in [
            (
                &[
                    (2, 10, 6, 4),
                    (10, 14, 6, 14),
                    (18, 14, 6, 10),
                    (26, 14, 6, 10),
                    (34, 12, 6, 10),
                ][..],
                14.0,
            ),
            (
                &[
                    (2, 10, 6, 4),
                    (10, 14, 6, 14),
                    (18, 14, 6, 10),
                    (26, 12, 6, 10),
                ][..],
                12.0,
            ),
        ] {
            let est = estimate(&boxes(50, 40, rects));
            assert_eq!((est.glyphs, est.lines), (rects.len(), 1));
            assert_eq!(est.px, Some(ascent * K));
        }
    }

    #[test]
    fn the_variation_is_that_of_the_ascents() {
        // 4 lines of 10 px glyphs. One glyph of every other line reaches 14 px
        // below the baseline, so the line boxes are 10 and 24 px high, a
        // variation of 0.41.
        let rects: Vec<_> = (0..28)
            .map(|i| {
                let h = if i % 14 == 0 { 24 } else { 10 };
                (4 + i % 7 * 10, 4 + i / 7 * 35, 6, h)
            })
            .collect();
        let est = estimate(&boxes(90, 160, &rects));
        assert_eq!((est.glyphs, est.lines), (28, 4));
        assert_eq!(est.confidence, Confidence::High);
    }

    #[test]
    fn the_variation_is_not_that_of_the_core_bands() {
        // 4 lines with an ascent of 20 px. In every other line, 6 of the 7
        // glyphs are only 6 px high.
        let rects: Vec<_> = (0..28)
            .map(|i| {
                let h = if i / 7 % 2 == 1 && i % 7 > 0 { 6 } else { 20 };
                (4 + i % 7 * 10, 24 + i / 7 * 35 - h, 6, h)
            })
            .collect();
        let est = estimate(&boxes(90, 160, &rects));
        assert_eq!((est.lines, est.px), (4, Some(20.0 * K)));
        assert_eq!(est.confidence, Confidence::High);
    }

    #[test]
    fn the_glyph_share_is_taken_before_the_height_filter() {
        // 21 glyphs, 5 tall bars that the height filter drops and 60 specks:
        // 26 of 86 components is 0.302, but 21 of 86 is 0.244.
        let mut rects: Vec<_> = (0..21)
            .map(|i| (4 + i % 7 * 10, 4 + i / 7 * 20, 6, 10))
            .collect();
        rects.extend((0..5).map(|i| (120 + i * 20, 40, 10, 30)));
        rects.extend((0..60).map(|i| (120 + i % 15 * 5, 4 + i / 15 * 5, 2, 2)));
        let est = estimate(&boxes(240, 80, &rects));
        assert_eq!(est.glyphs, 21);
        assert_eq!(est.confidence, Confidence::High);
    }

    #[test]
    fn wide_word_gap_is_one_line() {
        // 7 glyphs with 25 px (2.5 glyph heights) from the third to the
        // fourth, which is within MAX_GAP.
        let rects: Vec<_> = (0..7u32)
            .map(|c| (4 + c * 10 + if c >= 3 { 20 } else { 0 }, 4, 6, 10))
            .collect();
        let est = estimate(&boxes(120, 20, &rects));
        assert_eq!((est.glyphs, est.lines), (7, 1));
    }

    #[test]
    fn gap_above_the_limit_is_two_lines() {
        // 3 glyphs, then 3 glyphs 31 px further right: above 3 heights.
        let rects: Vec<_> = (0..6u32)
            .map(|c| (4 + c * 10 + if c >= 3 { 26 } else { 0 }, 4, 6, 10))
            .collect();
        let est = estimate(&boxes(120, 20, &rects));
        assert_eq!((est.glyphs, est.lines), (6, 2));
    }

    #[test]
    fn split_lines_are_merged() {
        // The short first glyph starts a line that the third glyph joins. The
        // second glyph starts another line that overlaps the first one.
        let est = estimate(&boxes(
            40,
            40,
            &[(2, 10, 6, 4), (10, 14, 6, 10), (18, 12, 6, 10)],
        ));
        assert_eq!((est.glyphs, est.lines), (3, 1));
    }

    #[test]
    fn dot_above_an_x_height_line_is_dropped() {
        // "min" with 14 px x-height glyphs: the dot of the "i" does not
        // overlap any of them vertically. It is alone on its line, so it is
        // dropped and 3 of the 4 components are counted.
        let est = estimate(&boxes(
            50,
            40,
            &[
                (4, 10, 10, 14),
                (18, 2, 4, 4),
                (18, 10, 4, 14),
                (28, 10, 10, 14),
            ],
        ));
        assert_eq!((est.glyphs, est.lines), (3, 1));
    }

    #[test]
    fn stepped_boxes_do_not_chain_into_one_tall_line() {
        // 8 glyphs of 10 px, each 4 px (40 %) lower than the previous one and
        // 4 px to the right of it. Each glyph overlaps the grown line box, so
        // the line box alone would chain all of them into one 38 px line.
        let rects: Vec<_> = (0..8u32).map(|i| (4 + i * 10, 4 + i * 4, 6, 10)).collect();
        let est = estimate(&boxes(100, 60, &rects));
        // Two neighbours overlap by 60 %, so pairs may join, but not three.
        assert!(est.lines >= 4, "{est:?}");
    }

    #[test]
    fn single_glyph_is_a_line() {
        let est = estimate(&boxes(20, 20, &[(4, 4, 6, 10)]));
        assert_eq!((est.glyphs, est.lines), (1, 1));
    }

    /// Draws a 1 px outline of the rectangle `(x, y, w, h)` in black.
    fn outline(img: &mut GrayImage, x: u32, y: u32, w: u32, h: u32) {
        for xx in x..x + w {
            img.put_pixel(xx, y, Luma([0]));
            img.put_pixel(xx, y + h - 1, Luma([0]));
        }
        for yy in y..y + h {
            img.put_pixel(x, yy, Luma([0]));
            img.put_pixel(x + w - 1, yy, Luma([0]));
        }
    }

    /// `grid(rows, per_row)` shifted by `(dx, dy)` inside a larger white image.
    fn grid_in(w: u32, h: u32, dx: u32, dy: u32, rows: u32, per_row: u32) -> GrayImage {
        let mut img = GrayImage::from_pixel(w, h, Luma([255]));
        for (x, y, p) in grid(rows, per_row).enumerate_pixels() {
            img.put_pixel(x + dx, y + dy, *p);
        }
        img
    }

    #[test]
    fn outline_is_not_a_glyph() {
        let plain = estimate(&grid_in(100, 80, 5, 5, 3, 7));
        let mut img = grid_in(100, 80, 5, 5, 3, 7);
        outline(&mut img, 2, 2, 80, 60);
        let est = estimate(&img);
        assert_eq!((est.lines, est.glyphs), (3, 21));
        assert_eq!(est, plain);
    }

    #[test]
    fn only_outlines_give_no_line() {
        let mut img = GrayImage::from_pixel(200, 100, Luma([255]));
        outline(&mut img, 5, 5, 80, 60);
        outline(&mut img, 100, 10, 80, 60);
        let est = estimate(&img);
        assert_eq!(est.px, None);
        assert_eq!(est.lines, 0);
    }

    #[test]
    fn tall_component_is_dropped() {
        let mut img = grid_in(120, 80, 0, 0, 3, 7);
        for y in 8..68 {
            for x in 90..96 {
                img.put_pixel(x, y, Luma([0]));
            }
        }
        let est = estimate(&img);
        assert_eq!((est.glyphs, est.lines), (21, 3));
    }

    #[test]
    fn fill_filter_drops_a_thin_shape_and_keeps_a_thicker_one() {
        // An L in a 20 x 20 box: 39 of 400 pixels (0.0975) with 1 px strokes,
        // 76 of 400 (0.19) with 2 px strokes.
        for (stroke, glyphs) in [(1, 0), (2, 1)] {
            let img = boxes(40, 40, &[(5, 5, stroke, 20), (5, 25 - stroke, 20, stroke)]);
            assert_eq!(estimate(&img).glyphs, glyphs, "stroke {stroke}");
        }
    }

    #[test]
    fn height_filter_is_relative_to_the_weighted_median() {
        // The text is 10 px high, so the limit is 25 px.
        for (height, glyphs) in [(25, 22), (26, 21)] {
            let mut img = grid_in(140, 80, 0, 0, 3, 7);
            image::imageops::replace(&mut img, &boxes(8, height, &[(0, 0, 8, height)]), 90, 4);
            assert_eq!(estimate(&img).glyphs, glyphs, "height {height}");
        }
    }

    #[test]
    fn small_marks_do_not_remove_taller_text() {
        // 21 glyphs of 6 x 16 px and 30 dots of 4 x 4 px. The dots are the
        // majority, so the plain median height is 4 px and its limit 10 px.
        let mut rects: Vec<_> = (0..21)
            .map(|i| (4 + i % 7 * 10, 4 + i / 7 * 30, 6, 16))
            .collect();
        rects.extend((0..30).map(|i| (150 + i % 5 * 20, 4 + i / 5 * 14, 4, 4)));
        let glyphs = glyph_spans(&boxes(260, 100, &rects)).boxes;
        assert_eq!(glyphs.len(), 51);
    }

    #[test]
    fn lone_glyphs_do_not_count_as_text_lines() {
        // Lone 16 px marks, each on its own rows and far from the text.
        let marks = |n: u32| (0..n).map(|i| (200, 4 + i * 20, 8, 16));
        let text = |rows: u32, per_row: u32| {
            (0..rows).flat_map(move |r| (0..per_row).map(move |c| (4 + c * 10, 4 + r * 20, 6, 10)))
        };
        let est = |rows, per_row, n| {
            let rects: Vec<_> = text(rows, per_row).chain(marks(n)).collect();
            estimate(&boxes(220, 260, &rects))
        };
        // Neither the line count nor the glyph count includes the marks.
        let two_lines = est(2, 12, 5);
        assert_eq!((two_lines.lines, two_lines.glyphs), (2, 24));
        assert_eq!(two_lines.confidence, Confidence::Low);
        let few_glyphs = est(3, 6, 5);
        assert_eq!((few_glyphs.lines, few_glyphs.glyphs), (3, 18));
        assert_eq!(few_glyphs.confidence, Confidence::Low);
        // The marks change neither the size nor the confidence.
        assert_eq!(est(3, 7, 12), est(3, 7, 0));
        assert_eq!(est(3, 7, 12).confidence, Confidence::High);
        // Two glyphs are enough for a text line.
        assert_eq!(est(10, 2, 0).confidence, Confidence::High);
    }

    #[test]
    fn only_lone_glyphs_is_low() {
        let rects: Vec<_> = (0..24)
            .map(|i| (4 + i % 4 * 50, 4 + i / 4 * 20, 6, 10))
            .collect();
        let est = estimate(&boxes(220, 130, &rects));
        assert_eq!((est.lines, est.glyphs), (24, 24));
        assert!(est.px.is_some());
        assert_eq!(est.confidence, Confidence::Low);
    }

    #[test]
    fn many_specks_give_low_confidence() {
        // 21 glyphs and specks of 2 x 2 px: 21 of 70 components is 0.3.
        for (specks, confidence) in [(49, Confidence::High), (50, Confidence::Low)] {
            let mut rects: Vec<_> = (0..21)
                .map(|i| (4 + i % 7 * 10, 4 + i / 7 * 20, 6, 10))
                .collect();
            rects.extend((0..specks).map(|i| (120 + i % 10 * 5, 4 + i / 10 * 5, 2, 2)));
            let est = estimate(&boxes(200, 80, &rects));
            assert_eq!(est.glyphs, 21);
            assert_eq!(est.confidence, confidence, "{specks} specks");
        }
    }

    #[test]
    fn text_in_filled_box() {
        // White 6 x 10 glyphs in a black box that fills the image.
        let mut img = GrayImage::from_pixel(100, 80, Luma([0]));
        for r in 0..3u32 {
            for c in 0..7u32 {
                for y in 0..10 {
                    for x in 0..6 {
                        img.put_pixel(10 + c * 10 + x, 10 + r * 20 + y, Luma([255]));
                    }
                }
            }
        }
        let est = estimate(&img);
        assert_eq!(est.lines, 3);
    }

    #[test]
    fn otsu_handles_counts_above_u32() {
        // 17 million white pixels: the sum of intensity x count is
        // 255 x 17e6 = 4.3e9, above u32::MAX.
        let mut hist = [0u64; 256];
        hist[255] = 17_000_000;
        hist[10] = 1_000_000;
        let level = otsu_from_histogram(&hist);
        assert!((10..255).contains(&level), "{level}");
    }
}
