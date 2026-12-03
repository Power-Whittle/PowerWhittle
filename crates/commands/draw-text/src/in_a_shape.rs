//! Draw Text's In a Shape: the words wrapped into a closed vector, following its outline.
//! Each line is as wide as the shape is at that height (less the border), so the text runs
//! round a circle or a heart rather than filling the box round it, and the letters are the
//! largest that let every word in.

use powerwhittle_core::font::{Align, Font};
use powerwhittle_core::geometry::{Path, Point, Rect};
use powerwhittle_core::polygon::{self, Corners};

/// Room kept under each line for letters that hang below it, as a share of the capital height.
const DESCENT: f64 = 0.25;

/// Sharp enough: the outline flattened to this, and the letter height searched to it (mm).
const TOLERANCE: f64 = 0.01;

/// One line placed: the words on it, its baseline, and the left and right of the room it has.
#[derive(Clone, Debug, PartialEq)]
struct Row {
    text: String,
    baseline: f64,
    left: f64,
    right: f64,
}

/// `text` wrapped into `outline`, `border` (percent of the shape's smaller side) clear of its
/// edge all round, at the largest capital height that fits every word, the lines lined up by
/// `align` within the room each has. Hard line breaks in `text` start new lines. `None`
/// when nothing fits (no text, or a border that leaves no room).
pub(crate) fn laid_out(
    font: &Font,
    text: &str,
    align: Align,
    outline: &Path,
    border: f64,
) -> Option<Vec<Path>> {
    let b = outline.bounds();
    let inset = b.size().x.min(b.size().y) * border / 100.0;
    let room = if inset > 0.0 {
        polygon::offset(std::slice::from_ref(outline), -inset, Corners::Round)
    } else {
        vec![outline.clone()]
    };
    let rings: Vec<Vec<Point>> = room
        .iter()
        .filter(|p| p.closed)
        .map(|p| p.flatten(TOLERANCE))
        .filter(|r| r.len() >= 3)
        .collect();
    let paragraphs: Vec<Vec<&str>> = text
        .lines()
        .map(|l| l.split_whitespace().collect())
        .collect();
    if rings.is_empty() || paragraphs.iter().all(Vec::is_empty) {
        return None;
    }
    let area = rings
        .iter()
        .flatten()
        .fold(Rect::new(rings[0][0], rings[0][0]), |r, &p| {
            Rect::new(r.min.min(p), r.max.max(p))
        });
    let fits = |h: f64, drop: f64| rows(font, &paragraphs, &rings, area, h, drop);
    // the largest height that fits: halve the gap between one that fits and one that does not
    let (mut small, mut big) = (0.0, area.size().y);
    if fits(big, 0.0).is_some() {
        small = big;
    } else {
        while big - small > TOLERANCE {
            let mid = f64::midpoint(small, big);
            if fits(mid, 0.0).is_some() {
                small = mid;
            } else {
                big = mid;
            }
        }
    }
    if small <= TOLERANCE {
        return None;
    }
    let h = small;
    // the block moved down into the middle of the room it leaves below it
    let slack = (1..=40)
        .map(|i| area.size().y * f64::from(i) / 40.0)
        .take_while(|&d| fits(h, d).is_some())
        .last()
        .unwrap_or(0.0);
    let placed = fits(h, slack / 2.0).or_else(|| fits(h, 0.0))?;
    let scale = h / font.cap_height;
    Some(
        placed
            .into_iter()
            .flat_map(|row| {
                let w = font.width(&row.text) * scale;
                let x = match align {
                    Align::Left => row.left,
                    Align::Center => f64::midpoint(row.left, row.right) - w / 2.0,
                    Align::Right => row.right - w,
                };
                font.layout(&row.text, h, Align::Left, Point::new(x, row.baseline))
            })
            .collect(),
    )
}

/// The words placed line by line from the top of `area`, `drop` below it, at capital height
/// `h`: each line takes as many words as fit the widest room the shape has across it, a line
/// with room for no word is left empty. `None` when the words run out of room.
fn rows(
    font: &Font,
    paragraphs: &[Vec<&str>],
    rings: &[Vec<Point>],
    area: Rect,
    h: f64,
    drop: f64,
) -> Option<Vec<Row>> {
    let scale = h / font.cap_height;
    let pitch = font.line_pitch * scale;
    let space = font.width(" ") * scale;
    let mut out = vec![];
    let mut baseline = area.max.y - drop - h;
    for words in paragraphs {
        let mut next = 0;
        // an empty line still takes its line
        let mut first = true;
        while next < words.len() || first {
            first = false;
            if baseline - DESCENT * h < area.min.y {
                return None;
            }
            let (left, right) = widest(rings, baseline - DESCENT * h, baseline + h);
            let mut text = String::new();
            let mut width = 0.0;
            while let Some(word) = words.get(next) {
                let w = font.width(word) * scale;
                let grown = if text.is_empty() {
                    w
                } else {
                    width + space + w
                };
                if grown > right - left {
                    break;
                }
                if !text.is_empty() {
                    text.push(' ');
                }
                text.push_str(word);
                width = grown;
                next += 1;
            }
            out.push(Row {
                text,
                baseline,
                left,
                right,
            });
            baseline -= pitch;
        }
    }
    Some(out)
}

/// The widest stretch inside the rings all the way from `low` to `high`, or a stretch of no
/// width when there is none.
fn widest(rings: &[Vec<Point>], low: f64, high: f64) -> (f64, f64) {
    const SAMPLES: u32 = 6;
    // a hair inside, so a line touching the shape's top or bottom still finds it
    let (low, high) = (low + 1e-6, high - 1e-6);
    let mut common: Vec<(f64, f64)> = across(rings, low);
    for i in 1..=SAMPLES {
        let y = low + (high - low) * f64::from(i) / f64::from(SAMPLES);
        common = overlap(&common, &across(rings, y));
    }
    common
        .into_iter()
        .max_by(|a, b| (a.1 - a.0).total_cmp(&(b.1 - b.0)))
        .unwrap_or((0.0, 0.0))
}

/// Where the line across at `y` is inside the rings (even-odd), left to right.
fn across(rings: &[Vec<Point>], y: f64) -> Vec<(f64, f64)> {
    let mut xs: Vec<f64> = vec![];
    for ring in rings {
        for (i, a) in ring.iter().enumerate() {
            let b = ring[(i + 1) % ring.len()];
            // half-open, so a corner on the line counts once
            if (a.y <= y) != (b.y <= y) {
                xs.push(a.x + (y - a.y) / (b.y - a.y) * (b.x - a.x));
            }
        }
    }
    xs.sort_by(f64::total_cmp);
    xs.as_chunks::<2>().0.iter().map(|&[a, b]| (a, b)).collect()
}

/// Where two sets of stretches overlap.
fn overlap(a: &[(f64, f64)], b: &[(f64, f64)]) -> Vec<(f64, f64)> {
    let mut out = vec![];
    for &(a0, a1) in a {
        for &(b0, b1) in b {
            let (l, r) = (a0.max(b0), a1.min(b1));
            if r > l {
                out.push((l, r));
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use powerwhittle_core::font;
    use powerwhittle_core::testing::square;

    fn boxes() -> Font {
        font::load("Test Boxes", false, false, "HI").unwrap()
    }

    fn bounds(paths: &[Path]) -> Rect {
        paths.iter().map(Path::bounds).reduce(Rect::union).unwrap()
    }

    fn circle(r: f64) -> Path {
        let points: Vec<Point> = (0..360)
            .map(|i| {
                let a = f64::from(i).to_radians();
                Point::new(a.cos(), a.sin()) * r
            })
            .collect();
        Path::polyline(&points, true)
    }

    #[test]
    fn one_word_fills_a_square_to_its_border() {
        let paths = laid_out(
            &boxes(),
            "HI",
            Align::Center,
            &square(0.0, 0.0, 100.0),
            10.0,
        )
        .unwrap();
        let b = bounds(&paths);
        // 20 advances wide: 80 of room makes the capitals 40 tall
        assert!((b.size().y - 40.0).abs() < 0.05, "{b:?}");
        assert!(b.min.x >= 10.0 - 1e-6 && b.max.x <= 90.0 + 1e-6, "{b:?}");
        assert!(b.min.y >= 10.0 - 1e-6 && b.max.y <= 90.0 + 1e-6, "{b:?}");
    }

    #[test]
    fn lines_in_a_circle_are_shorter_near_its_top_and_bottom() {
        let text = "HI HI HI HI HI HI HI HI HI HI HI HI";
        let paths = laid_out(&boxes(), text, Align::Center, &circle(50.0), 0.0).unwrap();
        // every letter inside the circle
        for p in &paths {
            for corner in p.flatten(0.1) {
                assert!(corner.length() <= 50.0 + 1e-6, "{corner:?} outside");
            }
        }
        // the lines' widths: the middle ones wider than the top one
        let mut lines = std::collections::BTreeMap::<i64, (f64, f64)>::default();
        for p in &paths {
            let b = p.bounds();
            #[expect(clippy::cast_possible_truncation, reason = "a key per line")]
            let e = lines
                .entry(b.min.y.round() as i64)
                .or_insert((f64::INFINITY, f64::NEG_INFINITY));
            e.0 = e.0.min(b.min.x);
            e.1 = e.1.max(b.max.x);
        }
        let widths: Vec<f64> = lines.values().map(|(l, r)| r - l).collect();
        assert!(widths.len() >= 3, "{widths:?}");
        let top = *widths.last().unwrap();
        let middle = widths[widths.len() / 2];
        assert!(middle > top, "{widths:?}");
    }

    #[test]
    fn hard_line_breaks_start_new_lines() {
        let paths = laid_out(&boxes(), "H\nI", Align::Left, &square(0.0, 0.0, 100.0), 0.0).unwrap();
        let [h, i] = paths.try_into().unwrap();
        assert!(h.bounds().min.y > i.bounds().max.y, "H above I");
    }

    #[test]
    fn nothing_fits_with_no_words_or_no_room() {
        assert!(laid_out(&boxes(), "  ", Align::Left, &square(0.0, 0.0, 10.0), 0.0).is_none());
        assert!(laid_out(&boxes(), "HI", Align::Left, &square(0.0, 0.0, 10.0), 60.0).is_none());
    }
}
