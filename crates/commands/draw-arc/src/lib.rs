//! Draw Arc: counter-clockwise from the start angle to the end angle. In the 2D view it is
//! clicked out: its start, its end and a point it passes through ([`through`]), or with C
//! its centre, its start and where it stops ([`from_centre`]).

use powerwhittle_core::document::Document;
use powerwhittle_core::geometry::{Path, Point, Segment, polar};
use powerwhittle_core::params::Xy;
use powerwhittle_core::{
    Change, Command, CommandError, Drag, Form, Interactive, Meta, ensure_positive,
};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

pub struct DrawArc;

#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct Params {
    pub center: Xy,
    /// From the centre to the curve
    #[schemars(extend("x-unit" = "mm"), range(min = 0))]
    #[schemars(extend("x-dim" = "R", "x-diagram" = "diagrams/arc_radius.svg"))]
    pub radius: f64,
    /// Measured counter-clockwise from +X
    #[schemars(extend("x-unit" = "deg"))]
    pub start_angle: f64,
    /// Where the arc stops, measured counter-clockwise from the right (0° is to the right, 90°
    /// straight up)
    #[schemars(extend("x-unit" = "deg"))]
    pub end_angle: f64,
}

impl Default for Params {
    fn default() -> Self {
        Self {
            center: Xy::new(60.0, 60.0),
            radius: 30.0,
            start_angle: 0.0,
            end_angle: 90.0,
        }
    }
}

impl Command for DrawArc {
    const ID: &'static str = "draw_arc";
    type Params = Params;

    fn meta() -> Meta {
        Meta {
            label: "Draw Arc",
            group: "Create Vectors",
            icon: "drawing/create_vectors/draw_arc.png",
            shortcut: "",
            form: Form::Create,
        }
    }

    fn run(doc: &Document, p: &Params) -> Result<Change, CommandError> {
        ensure_positive("radius", p.radius)?;
        if (p.end_angle - p.start_angle).rem_euclid(360.0) == 0.0 {
            return Err(CommandError::InvalidParams(
                "start and end angle must differ (use Draw Circle for a full circle)".into(),
            ));
        }
        Ok(Change::add_and_select(doc, path(p)))
    }
}

impl Interactive for DrawArc {
    /// A drag: half a circle across it, counter-clockwise from where it began.
    fn from_drag(drag: Drag, current: &Params) -> Params {
        let centre = Point::new(
            f64::midpoint(drag.start.x, drag.end.x),
            f64::midpoint(drag.start.y, drag.end.y),
        );
        let start = angle(centre, drag.start);
        let radius = centre.distance(drag.start);
        if radius == 0.0 {
            return current.clone();
        }
        Params {
            center: Xy::new(centre.x, centre.y),
            radius,
            start_angle: start,
            end_angle: start + 180.0,
        }
    }
}

/// The arc `p` draws (its angles not checked).
pub fn path(p: &Params) -> Path {
    let center: Point = p.center.into();
    Path {
        start: polar(center, p.radius, p.start_angle),
        segments: vec![Segment::Arc {
            to: polar(center, p.radius, p.end_angle),
            center,
            ccw: true,
        }],
        closed: false,
    }
}

/// The direction from `centre` to `at`, in degrees counter-clockwise from +X (0 to 360).
fn angle(centre: Point, at: Point) -> f64 {
    (at.y - centre.y)
        .atan2(at.x - centre.x)
        .to_degrees()
        .rem_euclid(360.0)
}

/// The arc from `start` to `end` that passes through `on`, or none when the three are in a
/// line (or two are one point).
pub fn through(start: Point, end: Point, on: Point) -> Option<Params> {
    // the circle through all three: where the two chords' square-on bisectors cross
    let (ax, ay) = (start.x - on.x, start.y - on.y);
    let (bx, by) = (end.x - on.x, end.y - on.y);
    let across = 2.0 * (ax * by - ay * bx);
    let size = start
        .distance(on)
        .max(end.distance(on))
        .max(start.distance(end));
    if across.abs() <= 1e-9 * size * size {
        return None;
    }
    let (a2, b2) = (ax * ax + ay * ay, bx * bx + by * by);
    let centre = Point::new(
        on.x + (by * a2 - ay * b2) / across,
        on.y + (ax * b2 - bx * a2) / across,
    );
    let (from, to) = (angle(centre, start), angle(centre, end));
    // counter-clockwise from start passes `on` before `end`, or the arc runs the other way
    let ccw = |a: f64| (a - from).rem_euclid(360.0);
    let (start_angle, end_angle) = if ccw(angle(centre, on)) < ccw(to) {
        (from, to)
    } else {
        (to, from)
    };
    Some(Params {
        center: Xy::new(centre.x, centre.y),
        radius: centre.distance(start),
        start_angle,
        end_angle,
    })
}

/// The arc around `centre`, as far out as `start` and beginning there, on counter-clockwise
/// to the direction of `end`; none when `start` is the centre or `end` lies in its direction.
pub fn from_centre(centre: Point, start: Point, end: Point) -> Option<Params> {
    let radius = centre.distance(start);
    let (from, to) = (angle(centre, start), angle(centre, end));
    if radius <= 0.0 || centre.distance(end) <= 0.0 || (to - from).rem_euclid(360.0) == 0.0 {
        return None;
    }
    Some(Params {
        center: Xy::new(centre.x, centre.y),
        radius,
        start_angle: from,
        end_angle: to,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use powerwhittle_core::testing::{drawn_path, rejection};

    powerwhittle_core::contract_tests!(DrawArc);

    #[test]
    fn runs_counter_clockwise_between_the_angles_and_stays_open() {
        let path = drawn_path::<DrawArc>(&Params::default());
        assert!(!path.closed);
        assert!(path.start.distance(Point::new(90.0, 60.0)) < 1e-9);
        match path.segments[..] {
            [
                Segment::Arc {
                    to,
                    center,
                    ccw: true,
                },
            ] => {
                assert!(to.distance(Point::new(60.0, 90.0)) < 1e-9);
                assert_eq!(center, Point::new(60.0, 60.0));
            }
            _ => panic!("expected one counter-clockwise arc: {path:?}"),
        }
    }

    /// Where an arc with `p` starts and ends, and the point half way round it.
    fn ends_and_middle(p: &Params) -> (Point, Point, Point) {
        let path = drawn_path::<DrawArc>(p);
        let centre: Point = p.center.into();
        let half = (p.end_angle - p.start_angle).rem_euclid(360.0) / 2.0;
        (
            path.start,
            path.segments[0].end(),
            polar(centre, p.radius, p.start_angle + half),
        )
    }

    #[test]
    fn three_clicks_make_the_arc_from_the_first_to_the_second_through_the_third() {
        let (first, second) = (Point::new(0.0, 0.0), Point::new(20.0, 0.0));
        // above the chord, and below it: the arc bends the way of the third click
        for (on, middle) in [
            (Point::new(10.0, 10.0), Point::new(10.0, 10.0)),
            (Point::new(10.0, -10.0), Point::new(10.0, -10.0)),
        ] {
            let p = through(first, second, on).expect("an arc");
            assert!((p.radius - 10.0).abs() < 1e-9, "{p:?}");
            let (begins, ends, middle_at) = ends_and_middle(&p);
            assert!(
                (begins.distance(first) < 1e-9 && ends.distance(second) < 1e-9)
                    || (begins.distance(second) < 1e-9 && ends.distance(first) < 1e-9),
                "{begins:?} {ends:?}"
            );
            assert!(
                middle_at.distance(middle) < 1e-9,
                "bends through {on:?}: {middle_at:?}"
            );
        }
        // a flat third click: past a half circle, the long way round
        let p = through(first, second, Point::new(10.0, 2.0)).expect("an arc");
        let (.., m) = ends_and_middle(&p);
        assert!(m.y > 0.0, "{p:?} {m:?}");
        assert!(
            through(first, second, Point::new(30.0, 0.0)).is_none(),
            "in a line"
        );
        assert!(
            through(first, first, Point::new(3.0, 4.0)).is_none(),
            "one point twice"
        );
    }

    #[test]
    fn centre_clicks_make_the_arc_round_the_centre_counter_clockwise() {
        let c = Point::new(10.0, 10.0);
        let p = from_centre(c, Point::new(20.0, 10.0), Point::new(10.0, 40.0)).expect("an arc");
        assert!((p.radius - 10.0).abs() < 1e-9);
        let (s, e, _) = ends_and_middle(&p);
        assert!(s.distance(Point::new(20.0, 10.0)) < 1e-9);
        assert!(
            e.distance(Point::new(10.0, 20.0)) < 1e-9,
            "on the circle: {e:?}"
        );
        assert!(from_centre(c, c, Point::new(0.0, 0.0)).is_none());
        assert!(from_centre(c, Point::new(20.0, 10.0), Point::new(30.0, 10.0)).is_none());
    }

    #[test]
    fn a_drag_makes_half_a_circle_across_it() {
        let drag = Drag {
            start: Point::new(0.0, 0.0),
            end: Point::new(20.0, 0.0),
            from_center: false,
            constrain: false,
        };
        let p = DrawArc::from_drag(drag, &Params::default());
        let (s, e, m) = ends_and_middle(&p);
        assert!(s.distance(drag.start) < 1e-9 && e.distance(drag.end) < 1e-9);
        assert!(m.distance(Point::new(10.0, -10.0)) < 1e-9, "{m:?}");
    }

    #[test]
    fn rejects_a_full_turn() {
        assert_eq!(
            rejection::<DrawArc>(&Params {
                end_angle: 360.0,
                ..Params::default()
            }),
            "Start and end angle must differ (use Draw Circle for a full circle)."
        );
    }
}
