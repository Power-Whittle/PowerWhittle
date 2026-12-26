//! Dimensions: a length, horizontal or vertical dimension between two points, an angle at a
//! corner or an arc's radius or diameter, as vectors: extension lines, a dimension line with
//! arrow heads, and the measurement in a font, grouped. The group keeps the dimension's
//! settings, so Shift-clicking it with the form open edits it. A pasted dimension keeps them;
//! a copy moved elsewhere (Array Copy, Copy Along Vectors) is plain grouped curves, since it
//! no longer sits on what was measured.

use powerwhittle_core::document::{Document, EntityId, Units};
use powerwhittle_core::font::{self, Align};
use powerwhittle_core::geometry::{Path, Point, Rect, Segment, polyline_distance};
use powerwhittle_core::glam::DAffine2;
use powerwhittle_core::params::Xy;
use powerwhittle_core::{
    Change, Command, CommandError, Drag, Form, Interactive, Meta, ensure_positive,
};
use schemars::{JsonSchema, Schema, SchemaGenerator, json_schema};
use serde::{Deserialize, Serialize};

pub struct Dimensions;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    /// The straight distance, in any direction
    #[default]
    #[schemars(title = "Length Dimension")]
    Length,
    /// The up-and-down distance only, however far apart the points are sideways
    #[schemars(title = "Vertical Dimension")]
    Vertical,
    /// The side-to-side distance only, however far apart the points are up and down
    #[schemars(title = "Horizontal Dimension")]
    Horizontal,
    /// The angle at a corner: drag from the corner to where the arc and its text go
    #[schemars(title = "Angle Dimension")]
    Angle,
    /// An arc's or circle's radius, or its diameter: drag from the arc to where the text goes
    #[schemars(title = "Arc Dimension")]
    Arc,
}

#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct Params {
    /// What to measure: a length, a horizontal or vertical distance, an angle or an arc
    pub kind: Kind,
    /// Drag from one point to the other to set both
    pub from: Xy,
    /// The second point measured
    pub to: Xy,
    /// The lettering the measurement is written in
    #[schemars(schema_with = "font_choices")]
    pub font: String,
    /// How tall the measurement's letters are
    #[schemars(extend("x-unit" = "mm"), range(min = 0))]
    pub text_height: f64,
    /// How many digits after the decimal point the measurement shows
    #[schemars(range(min = 0, max = 6))]
    pub decimal_places: u32,
    /// How far the dimension line sits from the measured points, to their left
    #[schemars(extend("x-unit" = "mm"))]
    pub offset: f64,
    /// Arc dimensions: the diameter instead of the radius
    #[serde(default)]
    #[schemars(title = "Show diameter", extend("x-show-when" = {"kind": "arc"}))]
    pub show_diameter: bool,
    /// Shown instead of the measurement when not empty
    #[schemars(title = "Use custom text")]
    pub custom_text: String,
    /// How far the text moves along the dimension line from its middle (round the arc for an
    /// angle, along the leader for an arc). Past an extension line, the line runs on to it.
    #[serde(default)]
    #[schemars(title = "Text along the line", extend("x-unit" = "mm"))]
    pub text_along: f64,
    /// How far the text moves away from the dimension line (outward for an angle). Far off,
    /// a leader joins it to the dimension.
    #[serde(default)]
    #[schemars(title = "Text off the line", extend("x-unit" = "mm"))]
    pub text_across: f64,
    /// How close the drag has to start to the corner or arc it measures
    #[serde(default = "default_reach")]
    #[schemars(skip)]
    pub reach: f64,
    /// The dimension being edited (its group): its shapes are replaced. Set when the form
    /// opens on one, or one is Shift-clicked.
    #[schemars(skip)]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub replaces: Option<u64>,
}

fn default_reach() -> f64 {
    2.0
}

fn font_choices(_: &mut SchemaGenerator) -> Schema {
    json_schema!({ "type": "string", "enum": font::installed(), "x-widget": "drop-down" })
}

impl Default for Params {
    fn default() -> Self {
        Self {
            kind: Kind::Length,
            from: Xy::new(10.0, 10.0),
            to: Xy::new(60.0, 10.0),
            font: font::installed().into_iter().next().unwrap_or_default(),
            text_height: 5.0,
            decimal_places: 2,
            offset: 10.0,
            show_diameter: false,
            custom_text: String::new(),
            text_along: 0.0,
            text_across: 0.0,
            reach: default_reach(),
            replaces: None,
        }
    }
}

/// A dimension laid out: everything it draws (its marks, then its letters), the box round its
/// letters, and the two ways its text moves: along the dimension line and off it.
struct Laid {
    paths: Vec<Path>,
    text: Option<Rect>,
    along: Point,
    across: Point,
}

/// The group record's key telling a dimension's settings from text's.
const COMMAND: &str = "command";

/// The box round `paths`; none for no paths.
fn bounds(paths: &[Path]) -> Option<Rect> {
    paths.iter().map(Path::bounds).reduce(Rect::union)
}

impl Params {
    fn text(&self, measured: String) -> String {
        if self.custom_text.is_empty() {
            measured
        } else {
            self.custom_text.clone()
        }
    }

    /// Whether the text was moved from where the dimension puts it.
    fn text_moved(&self) -> bool {
        self.text_along != 0.0 || self.text_across != 0.0
    }

    /// `text`'s letters, centered on the origin's baseline.
    fn letters(&self, text: &str) -> Result<Vec<Path>, CommandError> {
        let face = font::load(&self.font, false, false, text).map_err(CommandError::Failed)?;
        Ok(face.layout(text, self.text_height, Align::Center, Point::ZERO))
    }

    /// A leader from `from` on the dimension to the nearest edge of the text's box, when the
    /// text sits more than its height away.
    fn leader(&self, from: Point, text: Option<Rect>) -> Option<Path> {
        let text = text?;
        let to = from.clamp(text.min, text.max);
        (from.distance(to) > self.text_height).then(|| Path::polyline(&[from, to], false))
    }

    fn arrow(&self, tip: Point, back: Point, side: Point) -> Path {
        let head = self.text_height * 0.6;
        let wing = side * head * 0.3;
        Path::polyline(
            &[tip, tip + back * head + wing, tip + back * head - wing],
            true,
        )
    }

    /// A length in the job's units, to the decimal places asked.
    fn length_text(&self, doc: &Document, length: f64) -> String {
        let shown = match doc.job.units {
            Units::Mm => length,
            Units::Inch => length / 25.4,
        };
        format!("{shown:.*}", self.decimal_places as usize)
    }

    /// The dimension as its kind draws it, measuring what `doc` holds (less the dimension
    /// being edited, so it never measures itself).
    fn lay_out(&self, doc: &Document) -> Result<Laid, CommandError> {
        match self.kind {
            Kind::Angle => self.angle(doc),
            Kind::Arc => self.arc(doc),
            Kind::Length | Kind::Vertical | Kind::Horizontal => self.linear(doc),
        }
    }

    /// A length, horizontal or vertical dimension between the two points.
    fn linear(&self, doc: &Document) -> Result<Laid, CommandError> {
        let (a, b): (Point, Point) = (self.from.into(), self.to.into());
        let along = match self.kind {
            Kind::Horizontal => Point::new(b.x - a.x, 0.0),
            Kind::Vertical => Point::new(0.0, b.y - a.y),
            _ => b - a,
        };
        let length = along.length();
        if length <= 0.0 {
            return Err(CommandError::InvalidParams(
                "drag between two different points".into(),
            ));
        }
        let dir = along / length;
        let side = dir.perp();
        // the dimension line runs from a's foot to b's foot, `offset` to the left of a
        let start = a + side * self.offset;
        let end = start + dir * length;
        // extension lines leave a small gap at the measured point and run a little past
        let gap = self.text_height * 0.3;
        let extension = |from: Point, to: Point| {
            let out = (to - from).normalize_or_zero() * gap;
            Path::polyline(&[from + out, to + out], false)
        };
        let mut paths = vec![
            extension(a, start),
            extension(b, end),
            Path::polyline(&[start, end], false),
            self.arrow(start, dir, side),
            self.arrow(end, -dir, side),
        ];
        let local = self.letters(&self.text(self.length_text(doc, length)))?;
        // text centered above the middle of the line, turned with it, then moved as asked
        let middle = start.lerp(end, 0.5) + dir * self.text_along + side * (gap + self.text_across);
        let place = DAffine2::from_translation(middle) * DAffine2::from_angle(dir.to_angle());
        let letters: Vec<Path> = local.iter().map(|q| q.transformed(&place)).collect();
        let text = bounds(&letters);
        if self.text_moved() {
            // the text's middle, along the line from its start
            let at = length / 2.0 + self.text_along;
            // past an extension line: the line runs on from it to under the text's far end
            match bounds(&local) {
                Some(ink) if at > length => {
                    paths.push(Path::polyline(
                        &[end, start + dir * (at + ink.max.x)],
                        false,
                    ));
                }
                Some(ink) if at < 0.0 => {
                    paths.push(Path::polyline(
                        &[start, start + dir * (at + ink.min.x)],
                        false,
                    ));
                }
                _ => {}
            }
            paths.extend(self.leader(start + dir * at, text));
        }
        paths.extend(letters);
        Ok(Laid {
            paths,
            text,
            along: dir,
            across: side,
        })
    }

    /// The angle at the corner nearest the drag's start (two straight sides meeting), its
    /// arc at the drag's radius; with no corner near, the angle from the drag to a quarter
    /// turn on.
    fn angle(&self, doc: &Document) -> Result<Laid, CommandError> {
        use std::f64::consts::{FRAC_PI_2, PI, TAU};
        let (centre, at): (Point, Point) = (self.from.into(), self.to.into());
        let radius = centre.distance(at);
        if radius <= 0.0 {
            return Err(CommandError::InvalidParams(
                "drag from the corner to where the arc and its text go".into(),
            ));
        }
        let (a, b) = corner_arms(doc, centre, self.reach, self.replaces).unwrap_or_else(|| {
            let d = (at - centre) / radius;
            (d, d.perp())
        });
        // the sweep from one arm round to the other, the short way
        let turn = (b.to_angle() - a.to_angle()).rem_euclid(TAU);
        let (start, sweep) = if turn > PI {
            (b.to_angle(), TAU - turn)
        } else {
            (a.to_angle(), turn)
        };
        let gap = self.text_height * 0.3;
        // the arc's point `round` on from its start
        let on_arc = |round: f64| centre + Point::from_angle(start + round) * radius;
        let along = |t: f64| on_arc(sweep * t);
        let arc: Vec<Point> = (0..=32).map(|i| along(f64::from(i) / 32.0)).collect();
        let tangent = |t: f64| Point::from_angle(start + sweep * t + FRAC_PI_2);
        let mut paths = vec![
            Path::polyline(&arc, false),
            self.arrow(along(0.0), tangent(0.0), -Point::from_angle(start)),
            self.arrow(along(1.0), -tangent(1.0), -Point::from_angle(start + sweep)),
        ];
        // each arm drawn out to the arc, from a little off the corner
        for arm in [Point::from_angle(start), Point::from_angle(start + sweep)] {
            paths.push(Path::polyline(
                &[centre + arm * gap, centre + arm * (radius + gap)],
                false,
            ));
        }
        let local = self.letters(&self.text(format!(
            "{:.*}°",
            self.decimal_places as usize,
            sweep.to_degrees()
        )))?;
        // the text out past the arc's middle, then moved round it and off it as asked
        let out = Point::from_angle(start + sweep / 2.0);
        let middle = centre
            + out * (radius + gap + self.text_height / 2.0 + self.text_across)
            + out.perp() * self.text_along;
        let place = DAffine2::from_translation(middle);
        let letters: Vec<Path> = local.iter().map(|q| q.transformed(&place)).collect();
        let text = bounds(&letters);
        if self.text_moved()
            && let Some(ink) = text
        {
            // the text's bearing from the corner, round from the arc's start
            let round = ((ink.center() - centre).to_angle() - start).rem_euclid(TAU);
            let (past, before) = (round - sweep, TAU - round);
            let run_on = |from: f64, to: f64| {
                let points: Vec<Point> = (0..=16)
                    .map(|i| on_arc(from + (to - from) * f64::from(i) / 16.0))
                    .collect();
                Path::polyline(&points, false)
            };
            // round past an arm: the arc runs on to the text's bearing, the shorter way
            let reached = if round <= sweep {
                round
            } else if past <= before {
                paths.push(run_on(sweep, round));
                round
            } else {
                paths.push(run_on(-before, 0.0));
                -before
            };
            paths.extend(self.leader(on_arc(reached), text));
        }
        paths.extend(letters);
        Ok(Laid {
            paths,
            text,
            along: out.perp(),
            across: out,
        })
    }

    /// The radius (or diameter) of the arc or circle nearest the drag's start, its text at
    /// the drag's end with a leader to the arc.
    fn arc(&self, doc: &Document) -> Result<Laid, CommandError> {
        let (near, text_at): (Point, Point) = (self.from.into(), self.to.into());
        let (centre, radius) =
            nearest_arc(doc, near, self.reach, self.replaces).ok_or_else(|| {
                CommandError::Failed("drag from an arc or circle to where its radius goes".into())
            })?;
        let dir = (text_at - centre).normalize_or(Point::X);
        let tip = centre + dir * radius;
        let mut paths = vec![
            Path::polyline(&[text_at, tip], false),
            self.arrow(tip, (text_at - tip).normalize_or(dir), dir.perp()),
        ];
        let measured = if self.show_diameter {
            format!("⌀{}", self.length_text(doc, 2.0 * radius))
        } else {
            format!("R{}", self.length_text(doc, radius))
        };
        let local = self.letters(&self.text(measured))?;
        // the text at the leader's end, moved along the leader and off it as asked
        let middle = text_at + dir * self.text_along + dir.perp() * self.text_across;
        let place = DAffine2::from_translation(middle);
        let letters: Vec<Path> = local.iter().map(|q| q.transformed(&place)).collect();
        let text = bounds(&letters);
        if self.text_moved() {
            paths.extend(self.leader(text_at, text));
        }
        paths.extend(letters);
        Ok(Laid {
            paths,
            text,
            along: dir,
            across: dir.perp(),
        })
    }
}

/// Whether vector `id` belongs to `group`.
fn in_group(doc: &Document, id: EntityId, group: Option<u64>) -> bool {
    group.is_some_and(|g| doc.vector_groups.get(&id) == Some(&g))
}

/// The two sides meeting at the straight-line corner of any vector nearest `at`, within
/// `reach`, as unit directions away from the corner; the vectors of group `skip` left out.
fn corner_arms(doc: &Document, at: Point, reach: f64, skip: Option<u64>) -> Option<(Point, Point)> {
    let mut best: Option<(f64, Point, Point)> = None;
    for (&id, path) in &doc.vectors {
        if in_group(doc, id, skip) {
            continue;
        }
        let mut points: Vec<Point> = std::iter::once(path.start)
            .chain(path.segments.iter().map(Segment::end))
            .collect();
        let straight: Vec<bool> = path
            .segments
            .iter()
            .map(|s| matches!(s, Segment::Line { .. }))
            .collect();
        if path.closed && points.len() > 1 && points[0].distance(points[points.len() - 1]) < 1e-9 {
            points.pop();
        }
        let n = points.len();
        if n < 3 {
            continue;
        }
        for i in 0..n {
            let (before, after) = ((i + n - 1) % n, (i + 1) % n);
            if !path.closed && (i == 0 || i == n - 1) {
                continue;
            }
            // the side in ends at this point, the side out starts here
            if !straight[(i + n - 1) % n] || !straight[i % straight.len()] {
                continue;
            }
            let corner = points[i];
            let d = corner.distance(at);
            if d <= reach && best.is_none_or(|b| d < b.0) {
                let arm = |q: Point| (q - corner).normalize_or_zero();
                best = Some((d, arm(points[before]), arm(points[after])));
            }
        }
    }
    best.map(|(_, a, b)| (a, b))
}

/// The center and radius of the arc span of any vector nearest `at`, within `reach`; the
/// vectors of group `skip` left out.
fn nearest_arc(doc: &Document, at: Point, reach: f64, skip: Option<u64>) -> Option<(Point, f64)> {
    let mut best: Option<(f64, Point, f64)> = None;
    for (&id, path) in &doc.vectors {
        if in_group(doc, id, skip) {
            continue;
        }
        let mut from = path.start;
        for segment in &path.segments {
            if let Segment::Arc { center, .. } = *segment {
                let one = Path {
                    start: from,
                    segments: vec![*segment],
                    closed: false,
                };
                let d = polyline_distance(&one.flatten(0.01), at);
                if d <= reach && best.is_none_or(|b| d < b.0) {
                    best = Some((d, center, from.distance(center)));
                }
            }
            from = segment.end();
        }
    }
    best.map(|(_, centre, radius)| (centre, radius))
}

/// Where the dimension `p` writes its text: the box round its letters. None when it cannot
/// be drawn, or has no letters.
pub fn text_bounds(doc: &Document, p: &Params) -> Option<Rect> {
    p.lay_out(doc).ok()?.text
}

/// A drag starting on the text of the dimension being edited (`p.replaces`), within `reach`:
/// its settings with the text moved by the drag. None for any other drag.
pub fn text_drag(doc: &Document, p: &Params, drag: Drag, reach: f64) -> Option<Params> {
    p.replaces?;
    let laid = p.lay_out(doc).ok()?;
    let text = laid.text?;
    let margin = Point::splat(reach);
    if !Rect::new(text.min - margin, text.max + margin).contains(drag.start) {
        return None;
    }
    let by = drag.end - drag.start;
    Some(Params {
        text_along: p.text_along + by.dot(laid.along),
        text_across: p.text_across + by.dot(laid.across),
        ..p.clone()
    })
}

impl Command for Dimensions {
    const ID: &'static str = "dimensions";
    type Params = Params;

    fn meta() -> Meta {
        Meta {
            label: "Dimensions",
            group: "Create Vectors",
            icon: "drawing/create_vectors/dimensions.png",
            shortcut: "",
            form: Form::Apply,
        }
    }

    /// On a selected dimension, its own settings, so the form edits it.
    fn initial_params(doc: &Document) -> Params {
        doc.selection
            .iter()
            .filter_map(|id| doc.vector_groups.get(id))
            .find_map(|group| {
                let record = doc.texts.get(group)?;
                if record[COMMAND] != Self::ID {
                    return None;
                }
                let p: Params = serde_json::from_value(record.clone()).ok()?;
                Some(Params {
                    replaces: Some(*group),
                    ..p
                })
            })
            .unwrap_or_default()
    }

    fn run(doc: &Document, p: &Params) -> Result<Change, CommandError> {
        ensure_positive("text height", p.text_height)?;
        let Laid { paths, .. } = p.lay_out(doc)?;
        let group = p
            .replaces
            .filter(|g| doc.texts.contains_key(g))
            .unwrap_or_else(|| doc.next_group());
        let mut c = Change::builder(doc);
        for id in doc.group_members_of(group) {
            c.remove(id);
        }
        let ids: Vec<_> = paths.into_iter().map(|q| c.add(q)).collect();
        for &id in &ids {
            c.set_group(id, Some(group));
        }
        // the settings stay with the group, so the dimension can be edited again
        let mut record = serde_json::to_value(Params {
            replaces: None,
            ..p.clone()
        })
        .expect("params serialize");
        record[COMMAND] = Self::ID.into();
        c.set_text(group, Some(record));
        c.select(ids);
        Ok(c.finish())
    }
}

impl Interactive for Dimensions {
    fn from_drag(drag: Drag, current: &Params) -> Params {
        Params {
            from: Xy::new(drag.start.x, drag.start.y),
            to: Xy::new(drag.end.x, drag.end.y),
            ..current.clone()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use powerwhittle_core::testing::{after, document_with, rejection, run_on, square, vertices};

    powerwhittle_core::contract_tests!(Dimensions);

    fn bounds(doc: &Document) -> Rect {
        doc.selection
            .iter()
            .map(|id| doc.vectors[id].bounds())
            .reduce(Rect::union)
            .unwrap()
    }

    #[test]
    fn a_length_dimension_sits_offset_above_its_points_with_its_text() {
        let doc = after::<Dimensions>(&Params::default());
        let b = bounds(&doc);
        // from (10, 10) to (60, 10), the line 10 above; text 5 tall above that
        assert!(
            (b.min.x - 10.0).abs() < 1e-6 && (b.max.x - 60.0).abs() < 1e-6,
            "{b:?}"
        );
        assert!(b.max.y > 25.0 && b.max.y < 27.0, "{b:?}");
        let first = *doc.selection.iter().next().unwrap();
        assert_eq!(
            doc.group_members(first).len(),
            doc.selection.len(),
            "one group"
        );
    }

    #[test]
    fn vertical_dimensions_measure_only_height() {
        let p = Params {
            kind: Kind::Vertical,
            from: Xy::new(0.0, 0.0),
            to: Xy::new(30.0, 20.0),
            custom_text: "H".into(),
            ..Params::default()
        };
        let doc = after::<Dimensions>(&p);
        // the dimension line runs up 20 mm, 10 mm to the left of x = 0
        let line = doc
            .vectors
            .values()
            .find(|v| v.segments.len() == 1 && v.bounds().size().y > 19.0)
            .unwrap();
        let lb = line.bounds();
        assert!(
            (lb.min.x + 10.0).abs() < 1e-6 && (lb.size().y - 20.0).abs() < 1e-6,
            "{lb:?}"
        );
        let same = Params {
            to: Xy::new(30.0, 0.0),
            ..p
        };
        assert!(rejection::<Dimensions>(&same).contains("two different points"));
    }

    #[test]
    fn an_angle_dimension_measures_the_corner_it_starts_at_and_an_arc_one_a_radius() {
        let mut doc = document_with(vec![
            square(0.0, 0.0, 20.0),
            Path::circle(Point::new(60.0, 60.0), 15.0),
        ]);
        let mut c = Change::builder(&doc);
        c.select([]);
        doc.apply(&c.finish()).unwrap();
        // the square's corner at (20, 0): a right angle, its arc 10 out
        let angle = Params {
            kind: Kind::Angle,
            from: Xy::new(20.5, 0.0),
            to: Xy::new(10.0, 0.0),
            font: "Test Boxes".into(),
            ..Params::default()
        };
        run_on::<Dimensions>(&mut doc, &angle);
        let record = doc.texts.values().last().unwrap();
        assert_eq!(record["command"], "dimensions");
        assert_eq!(record["kind"], "angle");
        let b = bounds(&doc);
        assert!(
            b.min.x < 10.6 && b.max.y > 10.0,
            "the arc round the corner: {b:?}"
        );
        // no corner near: the drag and a quarter turn on
        let free = Params {
            from: Xy::new(100.0, 100.0),
            custom_text: "a".into(),
            ..angle.clone()
        };
        assert!(Dimensions::run(&doc, &free).is_ok());
        // the circle's radius, then its diameter
        let arc = Params {
            kind: Kind::Arc,
            from: Xy::new(75.0, 60.0),
            to: Xy::new(90.0, 60.0),
            font: "Test Boxes".into(),
            ..Params::default()
        };
        let before = doc.vectors.len();
        run_on::<Dimensions>(&mut doc, &arc);
        assert!(
            doc.vectors.len() > before + 2,
            "leader, arrow and the text's boxes"
        );
        let diameter = Params {
            show_diameter: true,
            ..arc.clone()
        };
        assert!(Dimensions::run(&doc, &diameter).is_ok());
        let nowhere = Params {
            from: Xy::new(100.0, 100.0),
            ..arc
        };
        assert!(rejection::<Dimensions>(&nowhere).contains("arc"));
    }

    #[test]
    fn a_dimension_opens_in_the_form_with_its_settings_and_is_replaced_when_edited() {
        let mut doc = after::<Dimensions>(&Params {
            custom_text: "W".into(),
            ..Params::default()
        });
        let p = Dimensions::initial_params(&doc);
        let group = p.replaces.expect("the dimension's group");
        assert_eq!(p.custom_text, "W");
        let members = doc.group_members_of(group).len();
        let vectors = doc.vectors.len();
        run_on::<Dimensions>(
            &mut doc,
            &Params {
                custom_text: "WW".into(),
                ..p
            },
        );
        assert_eq!(
            doc.vectors.len(),
            vectors + 1,
            "one more letter, the rest replaced"
        );
        assert_eq!(doc.group_members_of(group).len(), members + 1);
    }

    /// A dimension's output, summed: how many shapes, and sums over every vertex.
    fn fingerprint(doc: &Document, p: &Params) -> [f64; 5] {
        let change = Dimensions::run(doc, p).unwrap();
        let mut f = [0.0; 5];
        for path in change.added() {
            f[0] += 1.0;
            for q in powerwhittle_core::testing::vertices(path) {
                f[1] += q.x;
                f[2] += q.y;
                f[3] += q.x * q.y;
                f[4] += q.x * q.x + q.y * q.y;
            }
        }
        f
    }

    fn measured_doc() -> Document {
        document_with(vec![
            square(0.0, 0.0, 20.0),
            Path::circle(Point::new(60.0, 60.0), 15.0),
        ])
    }

    fn boxes(kind: Kind, from: Xy, to: Xy) -> Params {
        Params {
            kind,
            from,
            to,
            font: "Test Boxes".into(),
            ..Params::default()
        }
    }

    /// One of each kind on [`measured_doc`]: a slanted length, a vertical one below its
    /// points, the square's corner at (20, 0) and the circle's radius.
    fn one_of_each() -> [Params; 4] {
        [
            boxes(Kind::Length, Xy::new(10.0, 10.0), Xy::new(60.0, 30.0)),
            Params {
                offset: -7.0,
                ..boxes(Kind::Vertical, Xy::new(0.0, 0.0), Xy::new(30.0, 20.0))
            },
            boxes(Kind::Angle, Xy::new(20.5, 0.0), Xy::new(10.0, 0.0)),
            boxes(Kind::Arc, Xy::new(75.0, 60.0), Xy::new(90.0, 70.0)),
        ]
    }

    fn same(a: [f64; 5], b: [f64; 5]) -> bool {
        a.iter()
            .zip(b)
            .all(|(x, y)| (x - y).abs() <= 1e-6 * x.abs().max(1.0))
    }

    fn close(a: Point, b: Point) -> bool {
        a.distance(b) < 1e-6
    }

    /// The straight two-point lines `p` draws.
    fn lines(doc: &Document, p: &Params) -> Vec<(Point, Point)> {
        let change = Dimensions::run(doc, p).unwrap();
        change
            .added()
            .filter(|q| !q.closed && q.segments.len() == 1)
            .map(|q| (q.start, q.segments[0].end()))
            .collect()
    }

    fn count(doc: &Document, p: &Params) -> usize {
        Dimensions::run(doc, p).unwrap().added().count()
    }

    #[test]
    fn with_the_text_where_it_always_was_every_kind_draws_what_it_drew_before() {
        // each kind's output as it was before the text could move
        const BEFORE: [[f64; 5]; 4] = [
            // rounded to nine figures; compared to a millionth of each
            [
                10.0,
                1_171.969_696,
                1_201.992_656,
                39_702.814_543,
                83_627.105_181,
            ],
            [10.0, 201.5, 367.5, 2_156.25, 7_878.74],
            [
                10.0,
                875.562_501,
                586.937_499,
                7_387.652_563,
                19_691.744_569,
            ],
            [
                8.0,
                3_139.843_347,
                2_555.614_449,
                223_323.881_771,
                458_786.555_543,
            ],
        ];
        let doc = measured_doc();
        for (p, before) in one_of_each().into_iter().zip(BEFORE) {
            let now = fingerprint(&doc, &p);
            assert!(same(now, before), "{:?}: {now:?}", p.kind);
        }
    }

    #[test]
    fn a_dimension_saved_before_its_text_could_move_loads_with_the_text_in_place() {
        // a group record as dimensions were saved before
        let old = serde_json::json!({
            "kind": "length",
            "from": { "x": 10.0, "y": 10.0 },
            "to": { "x": 60.0, "y": 10.0 },
            "font": "Test Boxes",
            "text_height": 5.0,
            "decimal_places": 2,
            "offset": 10.0,
            "show_diameter": false,
            "custom_text": "",
            "reach": 2.0,
            "command": "dimensions"
        });
        let p: Params = serde_json::from_value(old.clone()).unwrap();
        assert_eq!((p.text_along, p.text_across), (0.0, 0.0));
        // in a job: the form opens on it with the text in place
        let mut doc = after::<Dimensions>(&p);
        let group = *doc.texts.keys().next().unwrap();
        let mut c = Change::builder(&doc);
        c.set_text(group, Some(old));
        doc.apply(&c.finish()).unwrap();
        let opened = Dimensions::initial_params(&doc);
        assert_eq!(opened.replaces, Some(group));
        assert_eq!((opened.text_along, opened.text_across), (0.0, 0.0));
        let fresh = measured_doc();
        assert!(same(
            fingerprint(&fresh, &p),
            fingerprint(&fresh, &boxes(p.kind, p.from, p.to))
        ));
    }

    #[test]
    fn text_moved_past_an_extension_line_has_the_dimension_line_run_on_under_it() {
        let doc = measured_doc();
        // from (10, 10) to (60, 10): the line from (10, 20) to (60, 20)
        let p = boxes(Kind::Length, Xy::new(10.0, 10.0), Xy::new(60.0, 10.0));
        let home = text_bounds(&doc, &p).expect("the text");
        // moved along, still between the extension lines: nothing more drawn
        let inside = Params {
            text_along: 10.0,
            ..p.clone()
        };
        assert_eq!(count(&doc, &inside), count(&doc, &p));
        let moved = text_bounds(&doc, &inside).unwrap();
        assert!(close(moved.center(), home.center() + Point::new(10.0, 0.0)));
        // past the right one: the line runs on from it to under the text's far end
        let right = Params {
            text_along: 40.0,
            ..p.clone()
        };
        let text = text_bounds(&doc, &right).unwrap();
        assert!(close(text.center(), home.center() + Point::new(40.0, 0.0)));
        assert!(text.min.x > 60.0, "{text:?}");
        assert!(
            lines(&doc, &right).iter().any(|&(a, b)| {
                let y = (a.y - 20.0).abs() < 1e-9 && (b.y - 20.0).abs() < 1e-9;
                y && (a.x.min(b.x) - 60.0).abs() < 1e-9 && a.x.max(b.x) >= text.max.x - 1e-9
            }),
            "the line on to the text: {:?}",
            lines(&doc, &right)
        );
        // past the left one: the same, the other way
        let left = Params {
            text_along: -40.0,
            ..p.clone()
        };
        let text = text_bounds(&doc, &left).unwrap();
        assert!(text.max.x < 10.0, "{text:?}");
        assert!(lines(&doc, &left).iter().any(|&(a, b)| {
            let y = (a.y - 20.0).abs() < 1e-9 && (b.y - 20.0).abs() < 1e-9;
            y && (a.x.max(b.x) - 10.0).abs() < 1e-9 && a.x.min(b.x) <= text.min.x + 1e-9
        }));
        // well off the line: a leader from the line under the text up to it
        let off = Params {
            text_across: 20.0,
            ..p
        };
        let text = text_bounds(&doc, &off).unwrap();
        assert!(close(text.center(), home.center() + Point::new(0.0, 20.0)));
        assert!(lines(&doc, &off).iter().any(|&(a, b)| {
            close(a, Point::new(35.0, 20.0)) && (b.y - text.min.y).abs() < 1e-9
        }));
    }

    #[test]
    fn an_angles_text_moved_round_past_its_arms_has_the_arc_run_on_and_a_leader() {
        use std::f64::consts::{FRAC_PI_2, PI};
        let doc = measured_doc();
        // the square's corner at (20, 0): the arc from straight up round to the left, 10.5 out
        // from the drag's start
        let p = boxes(Kind::Angle, Xy::new(20.5, 0.0), Xy::new(10.0, 0.0));
        let centre = Point::new(20.5, 0.0);
        let home = text_bounds(&doc, &p).unwrap();
        // a little way round, still inside the angle: nothing more drawn
        let inside = Params {
            text_along: 3.0,
            ..p.clone()
        };
        assert_eq!(count(&doc, &inside), count(&doc, &p));
        // round past the upright arm: the text follows the arc's tangent at its middle
        let past = Params {
            text_along: -30.0,
            ..p.clone()
        };
        let text = text_bounds(&doc, &past).unwrap();
        let tangent = Point::from_angle(0.75 * PI).perp();
        assert!(close(text.center(), home.center() + tangent * -30.0));
        let bearing = (text.center() - centre).to_angle();
        assert!(bearing < FRAC_PI_2, "past the arm: {bearing}");
        // the arc runs on round to the text's bearing
        let change = Dimensions::run(&doc, &past).unwrap();
        let on = Point::from_angle(bearing) * 10.5 + centre;
        assert!(
            change
                .added()
                .any(|q| vertices(q).iter().any(|&v| close(v, on))),
            "the arc reaches {on:?}"
        );
        // and a leader from there to the text
        assert!(
            lines(&doc, &past)
                .iter()
                .any(|&(a, b)| { close(a, on) && text.include(b) == text && !text.contains(a) })
        );
        assert!(count(&doc, &past) >= count(&doc, &p) + 2);
    }

    #[test]
    fn an_arcs_text_moved_off_its_leader_end_gets_a_leader_on_to_it() {
        let doc = measured_doc();
        let p = boxes(Kind::Arc, Xy::new(75.0, 60.0), Xy::new(90.0, 70.0));
        let home = text_bounds(&doc, &p).unwrap();
        let dir = Point::new(30.0, 10.0).normalize();
        let moved = Params {
            text_along: 30.0,
            text_across: 4.0,
            ..p.clone()
        };
        let text = text_bounds(&doc, &moved).unwrap();
        assert!(close(
            text.center(),
            home.center() + dir * 30.0 + dir.perp() * 4.0
        ));
        assert_eq!(count(&doc, &moved), count(&doc, &p) + 1);
        // on from the leader's end, where the drag ended, to the text's edge
        let end = Point::new(90.0, 70.0);
        assert!(
            lines(&doc, &moved)
                .iter()
                .any(|&(a, b)| close(a, end) && text.include(b) == text),
            "{:?}",
            lines(&doc, &moved)
        );
    }

    #[test]
    fn dragging_the_text_of_the_dimension_being_edited_moves_it_by_the_drag() {
        for p in one_of_each() {
            let mut doc = measured_doc();
            run_on::<Dimensions>(&mut doc, &p);
            let editing = Dimensions::initial_params(&doc);
            assert!(editing.replaces.is_some());
            let home = text_bounds(&doc, &editing).unwrap();
            let drag = |start: Point, by: Point| Drag {
                start,
                end: start + by,
                from_center: false,
                constrain: false,
            };
            let once = text_drag(
                &doc,
                &editing,
                drag(home.center(), Point::new(7.0, -3.0)),
                1.0,
            )
            .unwrap_or_else(|| panic!("{:?}: the drag takes the text", p.kind));
            let moved = text_bounds(&doc, &once).unwrap();
            assert!(
                close(moved.center(), home.center() + Point::new(7.0, -3.0)),
                "{:?}: {moved:?}",
                p.kind
            );
            // a second drag goes on from there
            let twice =
                text_drag(&doc, &once, drag(moved.center(), Point::new(2.0, 2.0)), 1.0).unwrap();
            let again = text_bounds(&doc, &twice).unwrap();
            assert!(close(again.center(), home.center() + Point::new(9.0, -1.0)));
            // a drag starting off the text, or with no dimension being edited, is no move
            let away = home.max + Point::new(5.0, 5.0);
            assert!(text_drag(&doc, &editing, drag(away, Point::X), 1.0).is_none());
            let new = Params {
                replaces: None,
                ..editing
            };
            assert!(text_drag(&doc, &new, drag(home.center(), Point::X), 1.0).is_none());
        }
    }

    #[test]
    fn an_edited_dimension_keeps_its_moved_text() {
        let mut doc = after::<Dimensions>(&Params {
            text_along: 12.0,
            text_across: -3.0,
            font: "Test Boxes".into(),
            ..Params::default()
        });
        let p = Dimensions::initial_params(&doc);
        assert_eq!((p.text_along, p.text_across), (12.0, -3.0));
        let group = p.replaces.unwrap();
        run_on::<Dimensions>(
            &mut doc,
            &Params {
                custom_text: "W".into(),
                ..p
            },
        );
        assert_eq!(doc.texts[&group]["text_along"], 12.0);
        assert_eq!(doc.texts[&group]["text_across"], -3.0);
        assert_eq!(Dimensions::initial_params(&doc).text_along, 12.0);
    }

    #[test]
    fn an_angle_edited_with_its_text_on_the_corner_still_measures_the_corner() {
        // the drag started 1.5 off the corner at (20, 0); the text moved onto that start, a
        // corner of its second letter's box right on it
        let p = Params {
            text_across: -(11.5 + 1.5 + 2.5),
            custom_text: "AB".into(),
            ..boxes(Kind::Angle, Xy::new(21.5, 0.0), Xy::new(10.0, 0.0))
        };
        let first = fingerprint(&measured_doc(), &p);
        let mut doc = measured_doc();
        run_on::<Dimensions>(&mut doc, &p);
        let editing = Dimensions::initial_params(&doc);
        assert!(
            same(fingerprint(&doc, &editing), first),
            "its own text is not a corner"
        );
    }
}
