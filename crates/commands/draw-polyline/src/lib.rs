//! Draw Line / Polyline: lines through a list of points, each span straight or (drawn with
//! a drag in the 2D view) a smooth curve; or one line from a start point, a length at an
//! angle.

use powerwhittle_core::document::Document;
use powerwhittle_core::geometry::{Path, Point, Segment};
use powerwhittle_core::params::Xy;
use powerwhittle_core::{Change, Command, CommandError, Drag, Form, Interactive, Meta};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

pub struct DrawPolyline;

/// How the line is set out.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Way {
    /// Through points clicked in the 2D view or typed in the list
    #[default]
    #[schemars(title = "Point to point")]
    Points,
    /// One line from its start point, so long, at an angle
    #[schemars(title = "Length and angle")]
    LengthAngle,
}

#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct Params {
    /// Point to point, or one line from a start point a length at an angle
    #[serde(default)]
    #[schemars(title = "Draw")]
    pub way: Way,
    /// The corners the line passes through, in order: click them in the 2D view, or type them
    /// here
    #[schemars(extend("x-show-when" = {"way": "points"}))]
    pub points: Vec<Xy>,
    /// Join the last point back to the first
    #[schemars(extend("x-show-when" = {"way": "points"}))]
    pub closed: bool,
    /// Where the line starts
    #[serde(default = "default_start")]
    #[schemars(title = "Start Point", extend("x-show-when" = {"way": "length_angle"}))]
    pub start: Xy,
    /// How long the line is
    #[serde(default = "default_length")]
    #[schemars(range(min = 0), extend("x-unit" = "mm", "x-show-when" = {"way": "length_angle"}))]
    pub length: f64,
    /// Which way it points from its start, counter-clockwise: 0 to the right, 90 up
    #[serde(default)]
    #[schemars(extend("x-unit" = "deg", "x-show-when" = {"way": "length_angle"}))]
    pub angle: f64,
    /// The curved spans' control points, span by span (the closing span last); a missing or
    /// empty one is straight
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[schemars(skip)]
    pub curves: Vec<Option<[Xy; 2]>>,
}

fn default_start() -> Xy {
    Xy::new(10.0, 10.0)
}

fn default_length() -> f64 {
    100.0
}

impl Default for Params {
    fn default() -> Self {
        let mut p = Self {
            way: Way::Points,
            points: vec![Xy::new(10.0, 10.0), Xy::new(110.0, 60.0)],
            closed: false,
            start: default_start(),
            length: default_length(),
            angle: 0.0,
            curves: vec![],
        };
        p.in_step();
        p
    }
}

impl Params {
    /// The end of the line set out by start, length and angle.
    pub fn end(&self) -> Point {
        let start: Point = self.start.into();
        start + self.length * Point::from_angle(self.angle.to_radians())
    }

    /// The way not in use made to say the same line as the one in use, so switching ways
    /// keeps the line: two points give a start, length and angle; a start, length and angle
    /// give two points. A polyline of more points, or closed, leaves them as they are.
    pub fn in_step(&mut self) {
        match self.way {
            Way::Points => {
                if let ([a, b], false) = (&self.points[..], self.closed) {
                    let (a, b): (Point, Point) = ((*a).into(), (*b).into());
                    self.start = Xy::new(a.x, a.y);
                    self.length = a.distance(b);
                    if self.length > 0.0 {
                        let d = b - a;
                        self.angle = d.y.atan2(d.x).to_degrees();
                    }
                }
            }
            Way::LengthAngle => {
                let end = self.end();
                self.points = vec![self.start, Xy::new(end.x, end.y)];
                self.closed = false;
                self.curves.clear();
            }
        }
    }
}

impl Command for DrawPolyline {
    const ID: &'static str = "draw_polyline";
    type Params = Params;

    fn meta() -> Meta {
        Meta {
            label: "Draw Line / Polyline",
            group: "Create Vectors",
            icon: "drawing/create_vectors/draw_line_polyline.png",
            shortcut: "",
            form: Form::Apply,
        }
    }

    /// A single straight line, read back both ways; any other path is not one this tool
    /// reopens (a rectangle is a polyline too, and its own tool edits it).
    fn params_from(path: &Path, current: &Params) -> Option<Params> {
        let ([Segment::Line { to }], false) = (&path.segments[..], path.closed) else {
            return None;
        };
        let mut p = Params {
            way: current.way,
            points: vec![Xy::new(path.start.x, path.start.y), Xy::new(to.x, to.y)],
            closed: false,
            curves: vec![],
            ..current.clone()
        };
        let way = p.way;
        p.way = Way::Points;
        p.in_step();
        p.way = way;
        Some(p)
    }

    fn run(doc: &Document, p: &Params) -> Result<Change, CommandError> {
        if p.way == Way::LengthAngle {
            if p.length <= 0.0 {
                return Err(CommandError::InvalidParams(
                    "set the length to more than 0".into(),
                ));
            }
            let path = Path::polyline(&[p.start.into(), p.end()], false);
            return Ok(Change::add_and_select(doc, path));
        }
        if p.points.len() < 2 {
            return Err(CommandError::InvalidParams(
                "click at least 2 points to draw a line".into(),
            ));
        }
        if p.closed && p.points.len() < 3 {
            return Err(CommandError::InvalidParams(
                "click at least 3 points to draw a closed shape".into(),
            ));
        }
        let points: Vec<Point> = p.points.iter().map(|&q| q.into()).collect();
        let ends = points[1..]
            .iter()
            .chain(p.closed.then_some(&points[0]))
            .copied();
        let segments = ends
            .enumerate()
            .map(|(i, to)| match p.curves.get(i).copied().flatten() {
                Some([c1, c2]) => Segment::Cubic {
                    c1: c1.into(),
                    c2: c2.into(),
                    to,
                },
                None => Segment::Line { to },
            })
            .collect();
        let path = Path {
            start: points[0],
            segments,
            closed: p.closed,
        };
        Ok(Change::add_and_select(doc, path))
    }
}

/// A drag is one straight line; the 2D view draws polylines point by point.
impl Interactive for DrawPolyline {
    fn from_drag(drag: Drag, current: &Params) -> Params {
        let mut p = Params {
            way: Way::Points,
            points: vec![
                Xy::new(drag.start.x, drag.start.y),
                Xy::new(drag.end.x, drag.end.y),
            ],
            closed: false,
            curves: vec![],
            ..current.clone()
        };
        p.in_step();
        p.way = current.way;
        p
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use powerwhittle_core::testing::{drawn_path, rejection, vertices};

    powerwhittle_core::contract_tests!(DrawPolyline);

    fn points(xy: &[(f64, f64)]) -> Vec<Xy> {
        xy.iter().map(|&(x, y)| Xy::new(x, y)).collect()
    }

    #[test]
    fn passes_through_every_point_in_order() {
        let p = Params {
            points: points(&[(0.0, 0.0), (10.0, 0.0), (10.0, 5.0)]),
            closed: false,
            curves: vec![],
            ..Params::default()
        };
        let v = vertices(&drawn_path::<DrawPolyline>(&p));
        assert_eq!(
            v,
            [
                Point::new(0.0, 0.0),
                Point::new(10.0, 0.0),
                Point::new(10.0, 5.0)
            ]
        );
    }

    #[test]
    fn closed_returns_to_the_first_point() {
        let p = Params {
            points: points(&[(0.0, 0.0), (10.0, 0.0), (10.0, 5.0)]),
            closed: true,
            curves: vec![],
            ..Params::default()
        };
        let path = drawn_path::<DrawPolyline>(&p);
        assert!(path.closed);
        assert_eq!(vertices(&path).last(), Some(&Point::new(0.0, 0.0)));
    }

    #[test]
    fn a_span_with_control_points_is_a_curve() {
        let p = Params {
            points: points(&[(0.0, 0.0), (10.0, 0.0), (10.0, 5.0)]),
            closed: true,
            curves: vec![None, Some([Xy::new(12.0, 1.0), Xy::new(12.0, 4.0)])],
            ..Params::default()
        };
        let path = drawn_path::<DrawPolyline>(&p);
        assert!(matches!(path.segments[0], Segment::Line { .. }));
        assert!(
            matches!(path.segments[1], Segment::Cubic { c1, .. } if c1 == Point::new(12.0, 1.0))
        );
        assert_eq!(path.segments.len(), 3, "the closing span, straight");
    }

    #[test]
    fn rejects_a_single_point() {
        let p = Params {
            points: points(&[(1.0, 1.0)]),
            closed: false,
            curves: vec![],
            ..Params::default()
        };
        assert_eq!(
            rejection::<DrawPolyline>(&p),
            "Click at least 2 points to draw a line."
        );
    }

    #[test]
    fn rejects_closing_fewer_than_three_points() {
        let p = Params {
            points: points(&[(0.0, 0.0), (1.0, 1.0)]),
            closed: true,
            curves: vec![],
            ..Params::default()
        };
        assert_eq!(
            rejection::<DrawPolyline>(&p),
            "Click at least 3 points to draw a closed shape."
        );
    }
}

#[cfg(test)]
mod length_and_angle {
    use super::*;
    use powerwhittle_core::testing::{drawn_path, vertices};

    fn near(a: Point, b: Point) -> bool {
        a.distance(b) < 1e-9
    }

    #[test]
    fn a_line_goes_its_length_from_the_start_at_its_angle() {
        let p = Params {
            way: Way::LengthAngle,
            start: Xy::new(10.0, 10.0),
            length: 25.0,
            angle: 90.0,
            ..Params::default()
        };
        let v = vertices(&drawn_path::<DrawPolyline>(&p));
        assert_eq!(v.len(), 2);
        assert!(near(v[0], Point::new(10.0, 10.0)));
        assert!(near(v[1], Point::new(10.0, 35.0)), "{:?}", v[1]);
    }

    #[test]
    fn switching_ways_keeps_the_line() {
        let mut p = Params {
            points: vec![Xy::new(0.0, 0.0), Xy::new(30.0, 40.0)],
            ..Params::default()
        };
        p.in_step();
        assert!((p.length - 50.0).abs() < 1e-9);
        assert!((p.angle - 53.130_102_354_155_98).abs() < 1e-9);
        p.way = Way::LengthAngle;
        p.length = 100.0;
        p.in_step();
        let end: Point = p.points[1].into();
        assert!(near(end, Point::new(60.0, 80.0)), "{end:?}");
    }

    #[test]
    fn a_drawn_line_reads_back_with_its_length_and_angle() {
        let line = Path::polyline(&[Point::new(5.0, 5.0), Point::new(5.0, -15.0)], false);
        let current = Params {
            way: Way::LengthAngle,
            ..Params::default()
        };
        let p = DrawPolyline::params_from(&line, &current).unwrap();
        assert_eq!(p.way, Way::LengthAngle, "the way in use stays");
        assert!((p.length - 20.0).abs() < 1e-9);
        assert!((p.angle + 90.0).abs() < 1e-9);
        let square = powerwhittle_core::testing::square(0.0, 0.0, 5.0);
        assert!(DrawPolyline::params_from(&square, &current).is_none());
    }

    #[test]
    fn a_dragged_line_fills_both_ways() {
        let drag = Drag {
            start: Point::new(0.0, 0.0),
            end: Point::new(0.0, 12.0),
            from_center: false,
            constrain: false,
        };
        let current = Params {
            way: Way::LengthAngle,
            ..Params::default()
        };
        let p = DrawPolyline::from_drag(drag, &current);
        assert_eq!(p.way, Way::LengthAngle);
        assert!((p.length - 12.0).abs() < 1e-9 && (p.angle - 90.0).abs() < 1e-9);
    }

    #[test]
    fn rejects_no_length() {
        let p = Params {
            way: Way::LengthAngle,
            length: 0.0,
            ..Params::default()
        };
        assert_eq!(
            powerwhittle_core::testing::rejection::<DrawPolyline>(&p),
            "Set the length to more than 0."
        );
    }
}
