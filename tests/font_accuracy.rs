//! Accuracy of the font-size estimator on synthetic fixtures.

mod support;

use pixctl::font::{estimate, Confidence};
use support::{jpeg_roundtrip, noise, photo_like, render_text, resize, Face, TextSpec};

const FACES: [Face; 3] = [Face::DejaVu, Face::Liberation, Face::Noto];

fn spec(face: Face, em_px: f32, lines: usize, invert: bool) -> TextSpec {
    TextSpec {
        face,
        em_px,
        lines,
        invert,
    }
}

#[test]
fn exact_sizes_within_tolerance() {
    for face in FACES {
        for em_px in [11.0, 14.0, 20.0, 24.0] {
            for invert in [false, true] {
                let est = estimate(&render_text(&spec(face, em_px, 6, invert)));
                let px = est.px.expect("a size is estimated");
                assert!(
                    (px - em_px).abs() <= 1.5,
                    "{face:?} {em_px} invert={invert}: estimated {px}"
                );
                assert_eq!(
                    est.confidence,
                    Confidence::High,
                    "{face:?} {em_px} {invert}"
                );
            }
        }
    }
}

#[test]
fn small_text_is_not_confidently_wrong() {
    for face in FACES {
        for em_px in [8.0, 9.0, 10.0] {
            for invert in [false, true] {
                let est = estimate(&render_text(&spec(face, em_px, 6, invert)));
                let ok = est.confidence == Confidence::Low
                    || est.px.is_some_and(|px| (px - em_px).abs() <= 1.5);
                assert!(ok, "{face:?} {em_px} invert={invert}: {est:?}");
            }
        }
    }
}

#[test]
fn survives_jpeg_and_scaling() {
    let base = render_text(&spec(Face::DejaVu, 14.0, 6, false));
    // The tolerance grows with the image: one pixel row of the 14 px text is
    // 1.5 rows after scaling.
    for (img, expected, tolerance) in [
        (jpeg_roundtrip(&base, 75), 14.0, 1.5),
        (resize(&base, 1.5), 21.0, 1.5 * 1.5),
    ] {
        let est = estimate(&img);
        assert_eq!(
            est.confidence,
            Confidence::High,
            "expected {expected}: {est:?}"
        );
        let px = est.px.expect("a size is estimated");
        assert!(
            (px - expected).abs() <= tolerance,
            "expected {expected}: {est:?}"
        );
    }
}

#[test]
fn noise_is_low_confidence() {
    for (w, h) in [(400, 300), (800, 600)] {
        for seed in 1..=8 {
            let est = estimate(&noise(w, h, seed));
            assert_eq!(
                est.confidence,
                Confidence::Low,
                "{w}x{h} seed {seed}: {est:?}"
            );
        }
    }
}

#[test]
fn speckle_is_low_confidence() {
    // Black pixels on white. At 12 to 22 % they form components of glyph size.
    for percent in [5, 12, 15, 18, 22, 27, 40] {
        for (w, h) in [(200, 150), (400, 300)] {
            for seed in 1..=8 {
                let mut img = noise(w, h, seed);
                for p in img.pixels_mut() {
                    p.0[0] = if u32::from(p.0[0]) * 100 < percent * 256 {
                        0
                    } else {
                        255
                    };
                }
                let est = estimate(&img);
                assert_eq!(
                    est.confidence,
                    Confidence::Low,
                    "{percent} % {w}x{h} seed {seed}: {est:?}"
                );
            }
        }
    }
}

/// `text` at the left of a white image that is `extra` px wider and at least
/// `min_h` px high, with black rectangles `(x, y, w, h)`, `x` counted from the
/// right edge of the text.
fn with_marks(
    text: &image::GrayImage,
    extra: u32,
    min_h: u32,
    marks: &[(u32, u32, u32, u32)],
) -> image::GrayImage {
    let mut img = image::GrayImage::from_pixel(
        text.width() + extra,
        text.height().max(min_h),
        image::Luma([255]),
    );
    image::imageops::replace(&mut img, text, 0, 0);
    for &(x, y, w, h) in marks {
        let mark = image::GrayImage::from_pixel(w, h, image::Luma([0]));
        image::imageops::replace(&mut img, &mark, i64::from(text.width() + x), y.into());
    }
    img
}

#[test]
fn marks_beside_the_text_do_not_change_the_size() {
    for face in FACES {
        for em_px in [14.0, 20.0] {
            let text = render_text(&spec(face, em_px, 3, false));
            let markers = |size| -> Vec<_> {
                (0..12)
                    .map(|i| (90 + i % 2 * 110, 10 + i / 2 * 30, size, size))
                    .collect()
            };
            // More dots than letters, but with a smaller summed height.
            let dots: Vec<_> = (0..150)
                .map(|i| (50 + i % 15 * 17, i / 15 * 20, 4, 4))
                .collect();
            for (name, marks) in [
                ("8 px markers", markers(8)),
                ("24 px markers", markers(24)),
                ("dot grid", dots),
            ] {
                let est = estimate(&with_marks(&text, 320, 200, &marks));
                let px = est.px.expect("a size is estimated");
                assert!(
                    est.confidence == Confidence::High && (px - em_px).abs() <= 1.5,
                    "{face:?} {em_px} {name}: {est:?}"
                );
            }
        }
    }
}

/// `small` and `large` are (em size in px, lines); `small` is above `large`.
fn two_sizes(face: Face, small: (f32, usize), large: (f32, usize)) -> image::GrayImage {
    let top = render_text(&spec(face, small.0, small.1, false));
    let bottom = render_text(&spec(face, large.0, large.1, false));
    let mut img = image::GrayImage::from_pixel(
        top.width().max(bottom.width()),
        top.height() + bottom.height(),
        image::Luma([255]),
    );
    image::imageops::replace(&mut img, &top, 0, 0);
    image::imageops::replace(&mut img, &bottom, 0, i64::from(top.height()));
    img
}

#[test]
fn clearly_smaller_text_is_reported() {
    for face in FACES {
        let est = estimate(&two_sizes(face, (9.0, 2), (16.0, 4)));
        let small = est.small_px.expect("small text is reported");
        assert_eq!(est.confidence, Confidence::High, "{face:?} {est:?}");
        assert!((small - 9.0).abs() <= 1.5, "{face:?} {est:?}");
        // Close sizes are not told apart.
        let est = estimate(&two_sizes(face, (10.0, 2), (12.0, 4)));
        assert_eq!(est.confidence, Confidence::High, "{face:?} {est:?}");
        assert!(est.px.unwrap() >= 11.0, "{face:?} {est:?}");
        assert_eq!(est.small_px, None, "{face:?} {est:?}");
        for em_px in [11.0, 14.0, 20.0, 24.0] {
            let est = estimate(&render_text(&spec(face, em_px, 6, false)));
            assert_eq!(est.small_px, None, "{face:?} {em_px} {est:?}");
        }
    }
}

#[test]
fn a_dense_dot_grid_beside_the_text_is_low_confidence() {
    // The dots are close enough to form lines, and there are more lines of dots
    // than lines of text. The estimate is then the size of the dots.
    let dots: Vec<_> = (0..240)
        .map(|i| (50 + i % 20 * 10, i / 20 * 10, 4, 4))
        .collect();
    for face in FACES {
        for em_px in [14.0, 20.0] {
            let text = render_text(&spec(face, em_px, 3, false));
            let est = estimate(&with_marks(&text, 300, 200, &dots));
            assert_eq!(est.confidence, Confidence::Low, "{face:?} {em_px} {est:?}");
        }
    }
}

#[test]
fn photo_like_is_low_confidence() {
    assert_eq!(
        estimate(&photo_like(400, 300, 1)).confidence,
        Confidence::Low
    );
}

#[test]
fn blank_white_and_blank_black_are_low_and_none() {
    for value in [0u8, 255] {
        for (w, h) in [(1, 1), (200, 100)] {
            let est = estimate(&image::GrayImage::from_pixel(w, h, image::Luma([value])));
            assert_eq!(est.px, None);
            assert_eq!(est.confidence, Confidence::Low);
            assert_eq!((est.lines, est.glyphs), (0, 0));
        }
    }
}

#[test]
fn few_lines_is_low_confidence() {
    let est = estimate(&render_text(&spec(Face::DejaVu, 14.0, 2, false)));
    assert_eq!(est.confidence, Confidence::Low);
}

#[test]
fn mixed_line_heights_are_low_confidence() {
    // Three lines at 11 px above three lines at 24 px: the ascents have a
    // coefficient of variation of about 0.38, above `MAX_CV`.
    let small = render_text(&spec(Face::DejaVu, 11.0, 3, false));
    let large = render_text(&spec(Face::DejaVu, 24.0, 3, false));
    let mut img = image::GrayImage::from_pixel(
        small.width().max(large.width()),
        small.height() + large.height(),
        image::Luma([255]),
    );
    image::imageops::replace(&mut img, &small, 0, 0);
    image::imageops::replace(&mut img, &large, 0, small.height() as i64);
    let est = estimate(&img);
    assert_eq!(est.lines, 6, "{est:?}");
    assert!(est.glyphs >= 20, "{est:?}");
    assert_eq!(est.confidence, Confidence::Low, "{est:?}");
}

#[test]
fn many_separate_lines_finish_in_bounded_time() {
    // 100,000 marks of 2 x 4 px, too far apart to share a line. Without the
    // search window, each one is compared with all the earlier ones.
    let img = image::GrayImage::from_fn(3200, 2500, |x, y| {
        image::Luma([if x % 16 < 2 && y % 5 < 4 { 0 } else { 255 }])
    });
    let start = std::time::Instant::now();
    let est = estimate(&img);
    let elapsed = start.elapsed();
    eprintln!("{elapsed:?}, {est:?}");
    assert_eq!(est.glyphs, 100_000);
    assert_eq!(est.confidence, Confidence::Low);
    assert!(elapsed.as_secs() < 30, "{elapsed:?}");
}
