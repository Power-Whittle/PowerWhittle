//! Text along a Path: one line of selected text (made with Draw Text) and a selected curve;
//! the letters are laid along the curve, above, on or below it, turned with it or upright.
//! The text stays editable: it keeps the curve and these settings, so selecting it alone
//! and running this again lays it out anew (the form opens with its settings).

use powerwhittle_core::document::{Document, EntityId};
use powerwhittle_core::font;
use powerwhittle_core::geometry::{Path, Point};
use powerwhittle_core::glam::{DAffine2, DVec2};
use powerwhittle_core::{Change, Command, CommandError, Form, Meta};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

pub struct TextOnACurve;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Size {
    /// The letters stay the size they are
    #[default]
    MaintainTextSize,
    /// The letters grow or shrink so the text runs the curve's whole length
    ScaleTextToFillCurve,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Position {
    /// The letters stand on top of the curve
    #[default]
    AboveCurve,
    /// The curve runs through the middle of the letters
    OnCurve,
    /// The letters hang below the curve
    BelowCurve,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Along {
    /// The text starts at the curve's start (a closed shape's top, or bottom for text
    /// under it)
    Left,
    /// The text is centered along the curve (on a closed shape's top, or bottom)
    #[default]
    Middle,
    /// The text ends at the curve's end (a closed shape's top, or bottom)
    Right,
}

/// Text flipped as it would be on a straight line, before it is laid on the path: to cut it
/// on a sign's back, to read in a mirror or through glass.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Mirror {
    /// As it reads
    #[default]
    None,
    /// Left to right: last letter first, each letter turned round
    X,
    /// Top to bottom: each letter upside down, still in order
    Y,
    /// Both: as turned half a turn round, then read from behind
    XAndY,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Turn {
    /// Each letter leans with the curve
    #[default]
    AlignToCurve,
    /// Every letter stays upright, as on the page
    KeepVertical,
}

#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct Params {
    /// Keep the letters their own size, or grow them to run the whole curve
    #[schemars(title = "Text size")]
    pub size: Size,
    /// Spacing between letters, as a share of their normal spacing: under 100% closes them
    /// up, over 100% spreads them out. 50% is the closest they go
    #[schemars(title = "Text spacing", extend("x-unit" = "%"), range(min = 50, max = 300))]
    pub spacing: f64,
    /// Which side of the curve the letters stand on
    #[schemars(title = "Text position")]
    pub position: Position,
    /// Put the text on the curve's other side
    pub text_on_other_side: bool,
    /// Gap between the curve and the text
    #[schemars(title = "Offset distance", extend("x-unit" = "mm"), range(min = 0))]
    pub offset: f64,
    /// Where along the curve the text starts
    #[schemars(title = "Text alignment")]
    pub alignment: Along,
    /// Whether each letter leans to follow the curve or stays upright
    #[schemars(title = "Letters")]
    pub turn: Turn,
    /// Flip the text as it would be on a straight line, then lay it on the path
    #[serde(default)]
    #[schemars(title = "Mirror text", extend("x-widget" = "row"))]
    pub mirror: Mirror,
}

impl Default for Params {
    fn default() -> Self {
        Self {
            size: Size::MaintainTextSize,
            spacing: 100.0,
            position: Position::AboveCurve,
            text_on_other_side: false,
            offset: 0.0,
            alignment: Along::Middle,
            turn: Turn::AlignToCurve,
            mirror: Mirror::None,
        }
    }
}

impl Command for TextOnACurve {
    const ID: &'static str = "text_on_a_curve";
    type Params = Params;

    fn meta() -> Meta {
        Meta {
            label: "Text along a Path",
            group: "Create Vectors",
            icon: "drawing/create_vectors/text_on_a_curve.png",
            shortcut: "",
            form: Form::Apply,
        }
    }

    fn initial_params(doc: &Document) -> Params {
        doc.selection
            .iter()
            .find_map(|id| doc.texts.get(doc.vector_groups.get(id)?))
            .and_then(|spec| Params::deserialize(&spec["on_curve"]["params"]).ok())
            .unwrap_or_default()
    }

    fn run(doc: &Document, p: &Params) -> Result<Change, CommandError> {
        let refuse = || {
            CommandError::Failed(
                "select a single line of text and the curve to wrap it onto".into(),
            )
        };
        let group = doc
            .selection
            .iter()
            .find_map(|id| {
                doc.vector_groups
                    .get(id)
                    .filter(|g| doc.texts.contains_key(g))
            })
            .copied()
            .ok_or_else(refuse)?;
        let letters: Vec<EntityId> = doc.group_members_of(group);
        let spec = &doc.texts[&group];
        // turned, mirrored or stretched since it was drawn (Move, Rotate, Mirror, Set Size)
        let place = powerwhittle_core::text_placement::of(spec);
        // a selected curve, or the one curved text was laid on before
        let curve = doc
            .selection
            .iter()
            .find(|id| !letters.contains(id))
            // a curve picked on the sheet, where the text's settings lay it out
            .map(|id| doc.vectors[id].transformed(&place.inverse()))
            .or_else(|| Path::deserialize(&spec["on_curve"]["curve"]).ok())
            .ok_or_else(refuse)?;
        let text = spec["text"].as_str().unwrap_or_default();
        if text.lines().count() != 1 {
            return Err(refuse());
        }
        let face = font::load(
            spec["font"].as_str().unwrap_or_default(),
            spec["bold"].as_bool().unwrap_or(false),
            spec["italic"].as_bool().unwrap_or(false),
            text,
        )
        .map_err(CommandError::Failed)?;
        let height = spec["height"].as_f64().unwrap_or(10.0);
        let mut kept = spec.clone();
        kept["on_curve"] = serde_json::json!({ "curve": curve, "params": p });
        let curve = oriented(curve, p);
        let base = Walk::new(&curve);
        let spread = p.spacing.max(MIN_SPACING) / 100.0;
        let natural = |h: f64| {
            let g = face.glyphs(text, h);
            g.last().map_or(0.0, |last| (last.0 + last.1) * spread)
        };
        // the letters' middle, off the curve: where they are spaced along, so the gaps stay
        // as on a straight line whatever the curve bends (Matthew, 2026-12-03)
        let middle_of = |h: f64| match p.position {
            Position::AboveCurve => p.offset + h / 2.0,
            Position::OnCurve => 0.0,
            Position::BelowCurve => -p.offset - h / 2.0,
        };
        let height = match p.size {
            Size::MaintainTextSize => height,
            Size::ScaleTextToFillCurve => {
                let w = natural(height);
                if w > 0.0 {
                    // the length along the letters' middle depends on their height: a few
                    // rounds settle it
                    let mut h = height * base.total / w;
                    for _ in 0..4 {
                        h = height * base.offset(middle_of(h)).total / w;
                    }
                    h
                } else {
                    height
                }
            }
        };
        let walk = base.offset(middle_of(height));
        let width = natural(height);
        // on a closed shape, the text is placed from its top (bottom, for text under it)
        let from = if curve.closed {
            walk.top_or_bottom(!matches!(p.position, Position::BelowCurve))
        } else {
            0.0
        };
        let start = from
            + match (p.alignment, curve.closed) {
                (Along::Left, _) => 0.0,
                (Along::Middle, false) => (walk.total - width) / 2.0,
                (Along::Right, false) => walk.total - width,
                (Along::Middle, true) => -width / 2.0,
                (Along::Right, true) => -width,
            };
        let placed = laid_along(&face, text, &walk, (height, width, spread, start), p);
        let mut c = Change::builder(doc);
        for &id in &letters {
            c.set_group(id, None);
            c.remove(id);
        }
        c.set_text(group, Some(kept));
        let ids: Vec<_> = (placed.iter())
            .map(|q| c.add(q.transformed(&place)))
            .collect();
        for &id in &ids {
            c.set_group(id, Some(group));
        }
        c.select(ids);
        if let Some(note) = too_tight(p.spacing) {
            c.note(note);
        }
        Ok(c.finish())
    }
}

/// The closest Text spacing (%) letters are put at: closer, they overlap and then run
/// backwards.
const MIN_SPACING: f64 = 50.0;

/// What to say when Text spacing `spacing` is closer than letters are put.
fn too_tight(spacing: f64) -> Option<String> {
    (spacing < MIN_SPACING).then(|| {
        format!(
            "Text spacing {spacing}% is too tight: the letters are spaced at 50%, the closest \
             they go"
        )
    })
}

/// The curve turned the way the text reads along it: a closed shape clockwise for text over
/// its top, counterclockwise for text under its bottom, so the letters read left to right
/// either way; then the other way round when the text is to be on the other side.
fn oriented(mut curve: Path, p: &Params) -> Path {
    if curve.closed {
        let clockwise = signed_area(&curve.flatten(powerwhittle_core::polygon::TOLERANCE)) < 0.0;
        let wanted = !matches!(p.position, Position::BelowCurve);
        if clockwise != wanted {
            curve = curve.reversed();
        }
    }
    if p.text_on_other_side {
        curve = curve.reversed();
    }
    curve
}

/// Each letter of `text` placed along `walk`, `height` tall, the line `width` long with
/// its gaps `spread`, starting `start` along it: turned with the path (or kept upright) about
/// its own middle, mirrored as `p` says.
fn laid_along(
    face: &font::Font,
    text: &str,
    walk: &Walk,
    (height, width, spread, start): (f64, f64, f64, f64),
    p: &Params,
) -> Vec<Path> {
    let (flip_x, flip_y) = match p.mirror {
        Mirror::None => (false, false),
        Mirror::X => (true, false),
        Mirror::Y => (false, true),
        Mirror::XAndY => (true, true),
    };
    let flip = DVec2::new(
        if flip_x { -1.0 } else { 1.0 },
        if flip_y { -1.0 } else { 1.0 },
    );
    let mut placed = Vec::new();
    for (x, advance, paths) in face.glyphs(text, height) {
        // mirrored left to right, the line runs from its end: the last letter first
        let from_start = x * spread + advance / 2.0;
        let middle = start
            + if flip_x {
                width - from_start
            } else {
                from_start
            };
        let (at, dir) = walk.at(middle);
        let angle = match p.turn {
            Turn::AlignToCurve => dir.to_angle(),
            Turn::KeepVertical => 0.0,
        };
        // each letter turned about its own middle
        let place = DAffine2::from_translation(at)
            * DAffine2::from_angle(angle)
            * DAffine2::from_scale(flip)
            * DAffine2::from_translation(DVec2::new(-advance / 2.0, -height / 2.0));
        placed.extend(paths.iter().map(|q| q.transformed(&place)));
    }
    placed
}

/// Twice the area `pts` enclose, positive when they run counterclockwise.
fn signed_area(pts: &[Point]) -> f64 {
    pts.iter()
        .zip(pts.iter().cycle().skip(1))
        .map(|(a, b)| a.x * b.y - b.x * a.y)
        .sum()
}

/// A path walked by distance along it: past an open one's ends straight on, round a closed
/// one again and again.
struct Walk {
    pts: Vec<Point>,
    lengths: Vec<f64>,
    total: f64,
    closed: bool,
}

impl Walk {
    fn new(path: &Path) -> Self {
        let mut pts = path.flatten(powerwhittle_core::polygon::TOLERANCE);
        if path.closed && pts.first() != pts.last() {
            pts.extend(pts.first().copied());
        }
        Self::through(pts, path.closed)
    }

    fn through(pts: Vec<Point>, closed: bool) -> Self {
        let mut lengths = vec![0.0];
        for pair in pts.windows(2) {
            lengths.push(lengths[lengths.len() - 1] + pair[0].distance(pair[1]));
        }
        let total = lengths[lengths.len() - 1];
        Self {
            pts,
            lengths,
            total,
            closed,
        }
    }

    /// The path moved `by` to its left (right when negative), each point along the two
    /// spans' it joins average direction.
    fn offset(&self, by: f64) -> Self {
        if by == 0.0 || self.pts.len() < 2 {
            return Self::through(self.pts.clone(), self.closed);
        }
        let n = self.pts.len();
        let dir = |i: usize| (self.pts[i + 1] - self.pts[i]).normalize_or_zero();
        let left = |d: Point| Point::new(-d.y, d.x);
        let moved = (0..n)
            .map(|i| {
                let before = if i > 0 {
                    Some(dir(i - 1))
                } else if self.closed {
                    Some(dir(n - 2))
                } else {
                    None
                };
                let after = if i + 1 < n {
                    Some(dir(i))
                } else if self.closed {
                    Some(dir(0))
                } else {
                    None
                };
                let along = match (before, after) {
                    (Some(a), Some(b)) => (a + b).normalize_or_zero(),
                    (Some(a), None) | (None, Some(a)) => a,
                    (None, None) => Point::ZERO,
                };
                // a corner keeps the gap to both spans
                let reach = before
                    .zip(after)
                    .map_or(1.0, |(a, _)| left(along).dot(left(a)).max(0.5));
                self.pts[i] + left(along) * (by / reach)
            })
            .collect();
        Self::through(moved, self.closed)
    }

    /// How far along the path its top is (its bottom, unless `top`): where a line straight
    /// up (down) from the middle of its box meets it, the furthest such place; its highest
    /// (lowest) point if none does.
    fn top_or_bottom(&self, top: bool) -> f64 {
        let key = |y: f64| if top { y } else { -y };
        let (lo, hi) = self
            .pts
            .iter()
            .fold((f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), p| {
                (lo.min(p.x), hi.max(p.x))
            });
        let middle = f64::midpoint(lo, hi);
        let crossing = self
            .pts
            .windows(2)
            .enumerate()
            .filter_map(|(i, pair)| {
                let (a, b) = (pair[0], pair[1]);
                let (x0, x1) = (a.x.min(b.x), a.x.max(b.x));
                if x1 - x0 <= f64::EPSILON || middle < x0 || middle > x1 {
                    return None;
                }
                let t = (middle - a.x) / (b.x - a.x);
                let y = a.y + (b.y - a.y) * t;
                Some((
                    key(y),
                    self.lengths[i] + (self.lengths[i + 1] - self.lengths[i]) * t,
                ))
            })
            .max_by(|a, b| a.0.total_cmp(&b.0))
            .map(|(_, along)| along);
        crossing.unwrap_or_else(|| {
            self.pts
                .iter()
                .enumerate()
                .max_by(|a, b| key(a.1.y).total_cmp(&key(b.1.y)))
                .map_or(0.0, |(i, _)| self.lengths[i])
        })
    }

    fn at(&self, along: f64) -> (Point, Point) {
        let along = if self.closed && self.total > 0.0 {
            along.rem_euclid(self.total)
        } else {
            along
        };
        let i = self
            .lengths
            .partition_point(|&l| l < along)
            .clamp(1, self.pts.len() - 1);
        let (from, to) = (self.pts[i - 1], self.pts[i]);
        let span = self.lengths[i] - self.lengths[i - 1];
        let dir = (to - from).normalize_or_zero();
        let part = if span > 0.0 {
            along - self.lengths[i - 1]
        } else {
            0.0
        };
        (from + dir * part, dir)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use powerwhittle_core::geometry::Rect;
    use powerwhittle_core::testing::run_on;

    /// "HI" in the test font (made by Draw Text's settings) and a 100 mm line up the y axis.
    fn text_and_line() -> Document {
        let mut doc = Document::default();
        let face = font::load("Test Boxes", false, false, "HI").unwrap();
        let mut c = Change::builder(&doc);
        let ids: Vec<_> = face
            .layout("HI", 10.0, font::Align::Left, Point::new(200.0, 0.0))
            .into_iter()
            .map(|q| c.add(q))
            .collect();
        for &id in &ids {
            c.set_group(id, Some(1));
        }
        c.set_text(
            1,
            Some(serde_json::json!({ "text": "HI", "font": "Test Boxes", "height": 10.0 })),
        );
        let line = c.add(Path::polyline(
            &[Point::new(0.0, 0.0), Point::new(0.0, 100.0)],
            false,
        ));
        let mut all = ids;
        all.push(line);
        c.select(all);
        let change = c.finish();
        doc.apply(&change).unwrap();
        doc
    }

    powerwhittle_core::contract_tests!(TextOnACurve, text_and_line);

    fn letters(doc: &Document) -> Rect {
        doc.selection
            .iter()
            .map(|id| doc.vectors[id].bounds())
            .reduce(Rect::union)
            .unwrap()
    }

    #[test]
    fn spacing_too_tight_is_raised_so_the_letters_keep_their_order() {
        let doc = text_and_line();
        let p = Params {
            spacing: -10.0,
            alignment: Along::Left,
            ..Params::default()
        };
        let change = TextOnACurve::run(&doc, &p).unwrap();
        assert!(
            change.notes.iter().any(|n| n.contains("50%")),
            "{:?}",
            change.notes
        );
        let mut doc = doc;
        doc.apply(&change).unwrap();
        let ys: Vec<f64> = doc
            .selection
            .iter()
            .map(|id| doc.vectors[id].bounds().min.y)
            .collect();
        assert!(ys[0] < ys[1], "H comes before I up the line: {ys:?}");
    }

    #[test]
    fn letters_turn_to_run_up_the_line_on_its_left() {
        let mut doc = text_and_line();
        let from_start = Params {
            alignment: Along::Left,
            ..Params::default()
        };
        run_on::<TextOnACurve>(&mut doc, &from_start);
        assert_eq!(doc.vectors.len(), 3, "two letters and the line");
        let b = letters(&doc);
        // running up the line, "above" is to its left: x from -10 to 0, y from 0 to 18
        assert!(
            (b.min.x + 10.0).abs() < 1e-6 && b.max.x.abs() < 1e-6,
            "{b:?}"
        );
        assert!(
            b.min.y.abs() < 1e-6 && (b.max.y - 18.0).abs() < 1e-6,
            "{b:?}"
        );
    }

    #[test]
    fn curved_text_stays_editable_with_its_curve_and_settings() {
        let mut doc = text_and_line();
        run_on::<TextOnACurve>(&mut doc, &Params::default());
        // the line is gone; only the curved letters are selected
        let line = *doc
            .vectors
            .keys()
            .find(|id| !doc.selection.contains(id))
            .unwrap();
        let mut c = Change::builder(&doc);
        c.remove(line);
        doc.apply(&c.finish()).unwrap();
        assert_eq!(TextOnACurve::initial_params(&doc).alignment, Along::Middle);
        let right = Params {
            alignment: Along::Right,
            ..Params::default()
        };
        run_on::<TextOnACurve>(&mut doc, &right);
        let b = letters(&doc);
        assert!(b.min.y > 75.0, "now at the line's end: {b:?}");
        assert_eq!(doc.vectors.len(), 2, "the letters replaced, not added");
        assert_eq!(TextOnACurve::initial_params(&doc).alignment, Along::Right);
        assert_eq!(doc.texts.values().next().unwrap()["text"], "HI");
    }

    #[test]
    fn filling_the_curve_and_keeping_upright() {
        let mut doc = text_and_line();
        let p = Params {
            size: Size::ScaleTextToFillCurve,
            turn: Turn::KeepVertical,
            position: Position::OnCurve,
            ..Params::default()
        };
        run_on::<TextOnACurve>(&mut doc, &p);
        let b = letters(&doc);
        // two advances fill 100 mm: the letters are 50 mm tall, upright
        assert!(b.size().y > 90.0, "{b:?}");
    }
    /// "HI" laid on `curve` with `p`: each letter's box, in order.
    fn laid_on(curve: Path, p: &Params) -> Vec<Rect> {
        let mut doc = text_and_line();
        let line = *doc
            .selection
            .iter()
            .find(|id| !doc.vector_groups.contains_key(id))
            .unwrap();
        let mut c = Change::builder(&doc);
        c.remove(line);
        let id = c.add(curve);
        let mut all: Vec<_> = doc
            .selection
            .iter()
            .copied()
            .filter(|&i| i != line)
            .collect();
        all.push(id);
        c.select(all);
        doc.apply(&c.finish()).unwrap();
        run_on::<TextOnACurve>(&mut doc, p);
        doc.selection
            .iter()
            .map(|id| doc.vectors[id].bounds())
            .collect()
    }

    /// A hump: half a circle of radius 50 over the origin, left to right.
    fn hump() -> Path {
        let pts: Vec<Point> = (0..=180)
            .map(|d| {
                let a = (180.0 - f64::from(d)).to_radians();
                Point::new(50.0 * a.cos(), 50.0 * a.sin())
            })
            .collect();
        Path::polyline(&pts, false)
    }

    #[test]
    fn letters_lifted_off_a_hump_keep_the_gap_they_have_on_a_straight_line() {
        let straight = laid_on(
            Path::polyline(&[Point::new(-50.0, 0.0), Point::new(50.0, 0.0)], false),
            &Params::default(),
        );
        let apart = |b: &[Rect]| b[0].center().distance(b[1].center());
        let lifted = Params {
            offset: 30.0,
            alignment: Along::Middle,
            ..Params::default()
        };
        let on_hump = laid_on(hump(), &lifted);
        let (want, got) = (apart(&straight), apart(&on_hump));
        assert!(
            (got - want).abs() < 0.05 * want,
            "{got} apart on the hump, {want} on a line"
        );
    }

    #[test]
    fn on_a_closed_shape_the_text_wraps_over_its_top_reading_left_to_right() {
        let p = Params {
            alignment: Along::Middle,
            ..Params::default()
        };
        // either way round, the start anywhere
        for circle in [
            Path::circle(Point::ZERO, 50.0),
            Path::circle(Point::ZERO, 50.0).reversed(),
        ] {
            let b = laid_on(circle, &p);
            let all = b[0].union(b[1]);
            assert!(all.min.y > 45.0, "over the top, outside: {all:?}");
            assert!(all.center().x.abs() < 1.0, "centered on the top: {all:?}");
            assert!(b[0].center().x < b[1].center().x, "H then I: {b:?}");
        }
        // below: under the bottom, still reading left to right
        let below = Params {
            position: Position::BelowCurve,
            ..p
        };
        let b = laid_on(Path::circle(Point::ZERO, 50.0), &below);
        let all = b[0].union(b[1]);
        assert!(all.max.y < -45.0, "under the bottom: {all:?}");
        assert!(b[0].center().x < b[1].center().x, "H then I: {b:?}");
    }

    #[test]
    fn on_an_open_path_the_text_starts_centred() {
        let b = laid_on(
            Path::polyline(&[Point::new(-50.0, 0.0), Point::new(50.0, 0.0)], false),
            &Params::default(),
        );
        // centered by the letters' advances: the last one's spacing past its ink counts
        let all = b[0].union(b[1]);
        assert!((all.min.x + 10.0).abs() < 1e-6, "{all:?}");
    }

    #[test]
    fn on_a_lopsided_shape_the_top_is_straight_up_from_its_middle() {
        // a right triangle: its highest point is its left corner, its top straight up from
        // its middle is half way along the slope
        let tri = Path::polyline(
            &[
                Point::new(0.0, 0.0),
                Point::new(100.0, 0.0),
                Point::new(0.0, 100.0),
            ],
            true,
        );
        let b = laid_on(tri, &Params::default());
        let all = b[0].union(b[1]);
        assert!((all.center().x - 50.0).abs() < 10.0, "{all:?}");
    }

    #[test]
    fn mirrored_left_to_right_the_last_letter_comes_first() {
        let line = || Path::polyline(&[Point::new(-50.0, 0.0), Point::new(50.0, 0.0)], false);
        let plain = laid_on(line(), &Params::default());
        let p = Params {
            mirror: Mirror::X,
            ..Params::default()
        };
        let mirrored = laid_on(line(), &p);
        assert!(
            mirrored[0].center().x > mirrored[1].center().x,
            "{mirrored:?}"
        );
        // the same band either way, flipped upside down too
        let p = Params {
            mirror: Mirror::XAndY,
            ..Params::default()
        };
        let both = laid_on(line(), &p);
        let band = |b: &[Rect]| b[0].union(b[1]);
        assert!((band(&both).min.y - band(&plain).min.y).abs() < 1e-6);
        assert!((band(&both).max.y - band(&plain).max.y).abs() < 1e-6);
    }
}
