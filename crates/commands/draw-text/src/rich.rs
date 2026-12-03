//! Rich text for Draw Text: bold, italic, underline, strike-through and size on any part of the
//! words, bullets and indents on any line, and where the block sits up and down.
//!
//! The words stay plain text (`Params::text`), so everything that reads text still reads it;
//! the styles sit beside them as runs over its characters. Typing in the text box moves the
//! runs with the words ([`after_edit`]); a button or Ctrl+B/I/U changes the picked words
//! ([`toggled`], [`sized`]).

use powerwhittle_core::font::{self, Align, Font};
use powerwhittle_core::geometry::{Path, Point, Rect};
use powerwhittle_core::glam::{DAffine2, DMat2, DVec2};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// How some characters look, over and above the text's own font, bold and italic.
#[expect(
    clippy::struct_excessive_bools,
    reason = "a word processor's four switches"
)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct Look {
    #[serde(default, skip_serializing_if = "is_false")]
    pub bold: bool,
    #[serde(default, skip_serializing_if = "is_false")]
    pub italic: bool,
    #[serde(default, skip_serializing_if = "is_false")]
    pub underline: bool,
    #[serde(default, skip_serializing_if = "is_false")]
    pub strike: bool,
    /// Capital height in mm, instead of the text's own
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub size: Option<f64>,
}

#[expect(
    clippy::trivially_copy_pass_by_ref,
    reason = "serde's skip test takes a reference"
)]
fn is_false(b: &bool) -> bool {
    !*b
}

impl Look {
    fn plain(&self) -> bool {
        *self == Self::default()
    }
}

/// A stretch of the text's characters (from `start` up to `end`, counted in characters)
/// that looks some way.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct Run {
    pub start: usize,
    pub end: usize,
    #[serde(flatten)]
    pub look: Look,
}

/// A line's bullet and indent.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct LineLook {
    #[serde(default, skip_serializing_if = "is_false")]
    pub bullet: bool,
    /// Steps in from the left, each two capital heights
    #[serde(default)]
    pub indent: u8,
}

/// Where the block sits up and down: against the anchor or box's top, its middle or its
/// bottom.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Upright {
    Top,
    Middle,
    #[default]
    Bottom,
}

/// How underlines and strike-throughs are drawn.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum LinesAs {
    /// A single line, for a V bit or a pen to follow
    #[default]
    Line,
    /// A thin closed bar, for a pocket or a laser fill
    Bar,
}

/// Each character's look, from the runs (`count` characters).
#[must_use]
pub fn looks(runs: &[Run], count: usize) -> Vec<Look> {
    let mut out = vec![Look::default(); count];
    for r in runs {
        for look in out.iter_mut().take(r.end.min(count)).skip(r.start) {
            *look = r.look;
        }
    }
    out
}

/// The runs that give each character `looks`: neighbours that look alike joined, plain
/// ones left out.
#[must_use]
pub fn runs(looks: &[Look]) -> Vec<Run> {
    let mut out: Vec<Run> = vec![];
    for (i, look) in looks.iter().enumerate() {
        if look.plain() {
            continue;
        }
        match out.last_mut() {
            Some(last) if last.end == i && last.look == *look => last.end = i + 1,
            _ => out.push(Run {
                start: i,
                end: i + 1,
                look: *look,
            }),
        }
    }
    out
}

/// The runs moved with an edit of the text from `old` to `new`: what was typed takes the
/// look of the character before it, what was deleted takes its looks with it.
#[must_use]
pub fn after_edit(runs_now: &[Run], old: &str, new: &str) -> Vec<Run> {
    let (old, new): (Vec<char>, Vec<char>) = (old.chars().collect(), new.chars().collect());
    let before = looks(runs_now, old.len());
    let same_start = old.iter().zip(&new).take_while(|(a, b)| a == b).count();
    let room = old.len().min(new.len()) - same_start;
    let same_end = old
        .iter()
        .rev()
        .zip(new.iter().rev())
        .take(room)
        .take_while(|(a, b)| a == b)
        .count();
    let typed = new.len() - same_end - same_start;
    // typed words continue the look of what they follow (else of what they lead into)
    let carried = if same_start > 0 {
        before[same_start - 1]
    } else {
        before
            .get(old.len() - same_end)
            .copied()
            .unwrap_or_default()
    };
    let mut after = before[..same_start].to_vec();
    after.extend(std::iter::repeat_n(carried, typed));
    after.extend_from_slice(&before[old.len() - same_end..]);
    runs(&after)
}

/// A look's switch: bold, italic, underline or strike-through.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Switch {
    Bold,
    Italic,
    Underline,
    Strike,
}

impl Switch {
    fn of(self, look: &mut Look) -> &mut bool {
        match self {
            Self::Bold => &mut look.bold,
            Self::Italic => &mut look.italic,
            Self::Underline => &mut look.underline,
            Self::Strike => &mut look.strike,
        }
    }
}

/// Whether every character from `start` to `end` has `switch` on.
#[must_use]
pub fn all_on(
    runs_now: &[Run],
    count: usize,
    (start, end): (usize, usize),
    switch: Switch,
) -> bool {
    let mut each = looks(runs_now, count);
    let (start, end) = (start.min(count), end.min(count));
    start < end && each[start..end].iter_mut().all(|l| *switch.of(l))
}

/// `switch` turned on for the characters from `start` to `end`, or off when every one of
/// them has it on already, as a word processor's button does.
#[must_use]
pub fn toggled(
    runs_now: &[Run],
    count: usize,
    (start, end): (usize, usize),
    switch: Switch,
) -> Vec<Run> {
    let on = !all_on(runs_now, count, (start, end), switch);
    let mut each = looks(runs_now, count);
    for look in &mut each[start.min(count)..end.min(count)] {
        *switch.of(look) = on;
    }
    runs(&each)
}

/// The characters from `start` to `end` given capital height `size` (`None`: the text's own).
#[must_use]
pub fn sized(
    runs_now: &[Run],
    count: usize,
    (start, end): (usize, usize),
    size: Option<f64>,
) -> Vec<Run> {
    let mut each = looks(runs_now, count);
    for look in &mut each[start.min(count)..end.min(count)] {
        look.size = size;
    }
    runs(&each)
}

/// The text's own settings that the rich layout starts from.
pub struct Base<'a> {
    pub font: &'a str,
    pub bold: bool,
    pub italic: bool,
    pub height: f64,
    pub align: Align,
    /// Baseline to baseline, as a factor of the font's own
    pub pitch: f64,
    pub lines_as: LinesAs,
}

/// The text laid out with its looks, bullets and indents: `anchor` is where the block's
/// left, centre or right edge (by `align`) meets its last baseline, its middle or its top
/// (by `upright`). A font that cannot be had is an error.
pub fn laid_out(
    text: &str,
    runs_now: &[Run],
    lines: &[LineLook],
    base: &Base,
    upright: Upright,
    anchor: Point,
) -> Result<Vec<Path>, String> {
    let mut fonts: HashMap<(bool, bool), Font> = HashMap::new();
    let mut font_for = |bold: bool, italic: bool| -> Result<Font, String> {
        if let Some(f) = fonts.get(&(bold, italic)) {
            return Ok(f.clone());
        }
        let f = font::load(base.font, bold, italic, text)?;
        fonts.insert((bold, italic), f.clone());
        Ok(f)
    };
    let count = text.chars().count();
    let each = looks(runs_now, count);
    let mut placed: Vec<(f64, f64, Vec<Path>)> = vec![]; // (line width, line pitch, paths at x=0)
    let mut at = 0;
    for (row, line) in text.split('\n').enumerate() {
        let chars: Vec<char> = line.chars().collect();
        let line_looks = &each[at..at + chars.len()];
        at += chars.len() + 1;
        let tallest = line_looks
            .iter()
            .map(|l| l.size.unwrap_or(base.height))
            .fold(base.height, f64::max);
        let line_look = lines.get(row).copied().unwrap_or_default();
        let mut x = f64::from(line_look.indent) * 2.0 * base.height;
        let mut paths = vec![];
        if line_look.bullet && !chars.is_empty() {
            paths.push(dot(
                Point::new(x + 0.3 * base.height, 0.4 * base.height),
                0.2 * base.height,
            ));
            x += base.height;
        }
        let mut pitch_font = None;
        // each stretch of characters that look alike, set in its own face and size
        let mut i = 0;
        while i < chars.len() {
            let look = line_looks[i];
            let mut j = i + 1;
            while j < chars.len() && line_looks[j] == look {
                j += 1;
            }
            let part: String = chars[i..j].iter().collect();
            let size = look.size.unwrap_or(base.height);
            let (bold, italic) = (base.bold || look.bold, base.italic || look.italic);
            let face = font_for(bold, italic)?;
            let width = set_part(&face, &part, (size, bold, italic), x, &mut paths);
            for (on, height) in [(look.underline, -0.15), (look.strike, 0.4)] {
                if on && width > 0.0 {
                    paths.push(rule(x, x + width, height * size, size, base.lines_as));
                }
            }
            if size >= tallest - 1e-9 {
                pitch_font = Some(face.line_pitch / face.cap_height);
            }
            x += width;
            i = j;
        }
        let ratio = if let Some(r) = pitch_font {
            r
        } else {
            let face = font_for(base.bold, base.italic)?;
            face.line_pitch / face.cap_height
        };
        placed.push((x, tallest * ratio * base.pitch, paths));
    }
    // baselines down from the first line; the block then moved onto the anchor
    let mut baseline = 0.0;
    let mut out = vec![];
    let mut first_top = None;
    let mut last_baseline = 0.0;
    for (row, (width, pitch, paths)) in placed.iter().enumerate() {
        if row > 0 {
            baseline -= pitch;
        }
        let left = match base.align {
            Align::Left => 0.0,
            Align::Center => -width / 2.0,
            Align::Right => -width,
        };
        let shift = DAffine2::from_translation(Point::new(left, baseline));
        let moved: Vec<Path> = paths.iter().map(|p| p.transformed(&shift)).collect();
        if first_top.is_none() {
            first_top = Some(baseline + base.height);
        }
        last_baseline = baseline;
        out.extend(moved);
    }
    let top = first_top.unwrap_or(base.height);
    let lift = match upright {
        Upright::Bottom => -last_baseline,
        Upright::Top => -top,
        Upright::Middle => -f64::midpoint(top, last_baseline),
    };
    let place = DAffine2::from_translation(anchor + Point::new(0.0, lift));
    Ok(out.iter().map(|p| p.transformed(&place)).collect())
}

/// `part` set in `face` at capital height `size` from `x` along the baseline, its paths
/// added to `paths`; how wide it is. A single-line font has no bold or italic face of its
/// own: its strokes are slanted for italic and doubled a hair apart for bold.
fn set_part(
    face: &Font,
    part: &str,
    (size, bold, italic): (f64, bool, bool),
    x: f64,
    paths: &mut Vec<Path>,
) -> f64 {
    let single_line = face
        .glyphs
        .values()
        .flat_map(|g| &g.paths)
        .all(|p| !p.closed);
    let mut width = 0.0;
    for (gx, advance, glyph) in face.glyphs(part, size) {
        let mut shapes = glyph;
        if single_line && italic {
            let shear =
                DAffine2::from_mat2(DMat2::from_cols(DVec2::new(1.0, 0.0), DVec2::new(0.2, 1.0)));
            shapes = shapes.iter().map(|p| p.transformed(&shear)).collect();
        }
        if single_line && bold {
            let beside = DAffine2::from_translation(Point::new(0.06 * size, 0.0));
            let again: Vec<Path> = shapes.iter().map(|p| p.transformed(&beside)).collect();
            shapes.extend(again);
        }
        let place = DAffine2::from_translation(Point::new(x + gx, 0.0));
        paths.extend(shapes.iter().map(|p| p.transformed(&place)));
        width = gx + advance;
    }
    width
}

/// A filled round dot: a bullet.
fn dot(centre: Point, r: f64) -> Path {
    let points: Vec<Point> = (0..24)
        .map(|i| {
            let a = f64::from(i) * std::f64::consts::TAU / 24.0;
            centre + Point::new(a.cos(), a.sin()) * r
        })
        .collect();
    Path::polyline(&points, true)
}

/// An underline or strike-through from `left` to `right` at `y`: a line, or a bar a
/// twentieth of the capital height thick.
fn rule(left: f64, right: f64, y: f64, size: f64, lines_as: LinesAs) -> Path {
    match lines_as {
        LinesAs::Line => Path::polyline(&[Point::new(left, y), Point::new(right, y)], false),
        LinesAs::Bar => {
            let t = size / 20.0;
            let r = Rect::new(
                Point::new(left, y - t / 2.0),
                Point::new(right, y + t / 2.0),
            );
            Path::polyline(
                &[
                    r.min,
                    Point::new(r.max.x, r.min.y),
                    r.max,
                    Point::new(r.min.x, r.max.y),
                ],
                true,
            )
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn bold(start: usize, end: usize) -> Run {
        Run {
            start,
            end,
            look: Look {
                bold: true,
                ..Look::default()
            },
        }
    }

    fn base() -> Base<'static> {
        Base {
            font: "Test Boxes",
            bold: false,
            italic: false,
            height: 10.0,
            align: Align::Left,
            pitch: 1.0,
            lines_as: LinesAs::Line,
        }
    }

    fn bounds(paths: &[Path]) -> Rect {
        paths.iter().map(Path::bounds).reduce(Rect::union).unwrap()
    }

    #[test]
    fn typing_inside_a_bold_word_keeps_it_bold_and_moves_what_follows() {
        // "ab cd" with "cd" bold; an x typed after "c" and the a deleted
        let runs_now = vec![bold(3, 5)];
        let typed = after_edit(&runs_now, "ab cd", "ab cxd");
        assert_eq!(typed, vec![bold(3, 6)]);
        let after = after_edit(&typed, "ab cxd", "b cxd");
        assert_eq!(after, vec![bold(2, 5)]);
        // typed at the very start: takes the look of what it leads into
        assert_eq!(after_edit(&[bold(0, 2)], "ab", "xab"), vec![bold(0, 3)]);
        // deleting the bold word takes its look with it
        assert_eq!(after_edit(&[bold(3, 5)], "ab cd", "ab "), vec![]);
    }

    #[test]
    fn a_button_turns_a_look_on_for_the_picked_words_or_off_when_all_have_it() {
        let on = toggled(&[], 5, (1, 3), Switch::Underline);
        assert_eq!(looks(&on, 5).iter().filter(|l| l.underline).count(), 2);
        let partly = toggled(&on, 5, (0, 3), Switch::Underline);
        assert_eq!(looks(&partly, 5).iter().filter(|l| l.underline).count(), 3);
        let off = toggled(&partly, 5, (0, 3), Switch::Underline);
        assert_eq!(off.len(), 0);
        let big = sized(&[], 5, (0, 1), Some(20.0));
        assert_eq!(looks(&big, 5)[0].size, Some(20.0));
    }

    #[test]
    fn a_bigger_word_stands_taller_and_widens_its_line() {
        let plain = laid_out("HI", &[], &[], &base(), Upright::Bottom, Point::ZERO).unwrap();
        let big = Run {
            start: 1,
            end: 2,
            look: Look {
                size: Some(20.0),
                ..Look::default()
            },
        };
        let mixed = laid_out("HI", &[big], &[], &base(), Upright::Bottom, Point::ZERO).unwrap();
        assert!((bounds(&plain).size().y - 10.0).abs() < 1e-9);
        assert!((bounds(&mixed).size().y - 20.0).abs() < 1e-9);
        assert!(bounds(&mixed).size().x > bounds(&plain).size().x);
    }

    #[test]
    fn underlines_strikes_bullets_and_indents_are_drawn() {
        let under = Run {
            start: 0,
            end: 2,
            look: Look {
                underline: true,
                strike: true,
                ..Look::default()
            },
        };
        let paths = laid_out("HI", &[under], &[], &base(), Upright::Bottom, Point::ZERO).unwrap();
        let open: Vec<&Path> = paths.iter().filter(|p| !p.closed).collect();
        assert_eq!(open.len(), 2, "an underline and a strike-through");
        assert!(
            open.iter().any(|p| p.bounds().max.y < 0.0),
            "underline below the baseline"
        );
        let bars = laid_out(
            "HI",
            &[under],
            &[],
            &Base {
                lines_as: LinesAs::Bar,
                ..base()
            },
            Upright::Bottom,
            Point::ZERO,
        )
        .unwrap();
        assert!(bars.iter().all(|p| p.closed), "bars are closed");
        let bulleted = laid_out(
            "H",
            &[],
            &[LineLook {
                bullet: true,
                indent: 1,
            }],
            &base(),
            Upright::Bottom,
            Point::ZERO,
        )
        .unwrap();
        assert_eq!(bulleted.len(), 2, "a dot and the letter");
        // one indent step is two capital heights: the dot starts past 20
        assert!(bounds(&bulleted).min.x > 20.0);
    }

    #[test]
    fn the_block_sits_on_the_anchor_by_its_bottom_middle_or_top() {
        let at =
            |upright| bounds(&laid_out("H\nH", &[], &[], &base(), upright, Point::ZERO).unwrap());
        assert!(
            at(Upright::Bottom).min.y.abs() < 1e-9,
            "last baseline on the anchor"
        );
        assert!(at(Upright::Top).max.y.abs() < 1e-9, "top on the anchor");
        let middle = at(Upright::Middle);
        assert!((middle.min.y + middle.max.y).abs() < 1e-9, "{middle:?}");
    }
}
