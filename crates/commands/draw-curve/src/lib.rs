//! Draw Curve: a smooth curve through a list of points, as Béziers whose tangent at each
//! point runs parallel to its neighbours (a Catmull-Rom spline).

use powerwhittle_core::document::Document;
use powerwhittle_core::geometry::{Path, Point, Segment};
use powerwhittle_core::params::Xy;
use powerwhittle_core::{Change, Command, CommandError, Drag, Form, Interactive, Meta};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

pub struct DrawCurve;

#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct Params {
    /// The points the curve passes through, in order: click them in the 2D view, or type them
    /// here
    pub points: Vec<Xy>,
    /// Join the last point back to the first, smoothly
    pub closed: bool,
    /// Handles pulled out of points while drawing (a drag in the 2D view); a point without
    /// any leaves and arrives as smoothly as its neighbours lead it
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[schemars(skip)]
    pub handles: Vec<Handles>,
}

/// A point's own handles: where the curve arrives from and where it leaves towards.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct Handles {
    /// Which point, counted from 0
    pub point: usize,
    /// The handle the curve arrives along, if the point has its own
    #[serde(default)]
    pub before: Option<Xy>,
    /// The handle the curve leaves along, if the point has its own
    #[serde(default)]
    pub after: Option<Xy>,
}

impl Default for Params {
    fn default() -> Self {
        Self {
            points: vec![
                Xy::new(10.0, 10.0),
                Xy::new(60.0, 60.0),
                Xy::new(110.0, 10.0),
            ],
            closed: false,
            handles: vec![],
        }
    }
}

impl Command for DrawCurve {
    const ID: &'static str = "draw_curve";
    type Params = Params;

    fn meta() -> Meta {
        Meta {
            label: "Draw Curve",
            group: "Create Vectors",
            icon: "drawing/create_vectors/draw_curve.png",
            shortcut: "",
            form: Form::Create,
        }
    }

    fn run(doc: &Document, p: &Params) -> Result<Change, CommandError> {
        let pts: Vec<Point> = p.points.iter().map(|&q| q.into()).collect();
        if pts.len() < 2 || (p.closed && pts.len() < 3) {
            return Err(CommandError::InvalidParams(
                "a curve needs at least 2 points (3 to close)".into(),
            ));
        }
        Ok(Change::add_and_select(
            doc,
            path_with(&pts, p.closed, &p.handles),
        ))
    }
}

impl Interactive for DrawCurve {
    /// A drag: a curve straight from where it began to where it ended (clicks add more).
    fn from_drag(drag: Drag, current: &Params) -> Params {
        Params {
            points: vec![
                Xy::new(drag.start.x, drag.start.y),
                Xy::new(drag.end.x, drag.end.y),
            ],
            closed: current.closed,
            handles: vec![],
        }
    }
}

/// The smooth curve through `pts` (at least one), closed back to the first or not.
pub fn path(pts: &[Point], closed: bool) -> Path {
    path_with(pts, closed, &[])
}

/// [`path`], the points with their own `handles` leaving and arriving along them.
pub fn path_with(pts: &[Point], closed: bool, handles: &[Handles]) -> Path {
    let own = |i: usize, after: bool| {
        handles
            .iter()
            .find(|h| h.point == i)
            .and_then(|h| if after { h.after } else { h.before })
            .map(Point::from)
    };
    let n = pts.len();
    let at = |i: isize| {
        if closed {
            pts[i.rem_euclid(n.cast_signed()).cast_unsigned()]
        } else {
            pts[i.clamp(0, n.cast_signed() - 1).cast_unsigned()]
        }
    };
    let spans = if closed { n } else { n.saturating_sub(1) };
    let segments = (0..spans.cast_signed())
        .map(|i| {
            let (a, b) = (at(i), at(i + 1));
            let (from, to) = (i.cast_unsigned(), (i.cast_unsigned() + 1) % n);
            Segment::Cubic {
                c1: own(from, true).unwrap_or_else(|| a + (b - at(i - 1)) / 6.0),
                c2: own(to, false).unwrap_or_else(|| b - (at(i + 2) - a) / 6.0),
                to: b,
            }
        })
        .collect();
    Path {
        start: pts[0],
        segments,
        closed,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use powerwhittle_core::testing::{drawn_path, rejection};

    powerwhittle_core::contract_tests!(DrawCurve);

    #[test]
    fn a_points_own_handles_shape_the_curve_there() {
        let p = Params {
            handles: vec![Handles {
                point: 1,
                before: Some(Xy::new(40.0, 70.0)),
                after: Some(Xy::new(80.0, 50.0)),
            }],
            ..Params::default()
        };
        let path = drawn_path::<DrawCurve>(&p);
        let [Segment::Cubic { c2, .. }, Segment::Cubic { c1, .. }] = path.segments[..] else {
            panic!("two Béziers: {path:?}");
        };
        assert_eq!((c2, c1), (Point::new(40.0, 70.0), Point::new(80.0, 50.0)));
        // old jobs, with no handles, read as before
        let old: Params =
            serde_json::from_value(serde_json::json!({ "points": [], "closed": false })).unwrap();
        assert_eq!(old.handles.len(), 0);
    }

    #[test]
    fn the_curve_passes_through_every_point() {
        let path = drawn_path::<DrawCurve>(&Params::default());
        assert_eq!(path.segments.len(), 2);
        assert_eq!(path.segments[0].end(), Point::new(60.0, 60.0));
        let closed = drawn_path::<DrawCurve>(&Params {
            closed: true,
            ..Params::default()
        });
        assert_eq!(closed.segments.len(), 3);
        assert_eq!(closed.segments[2].end(), Point::new(10.0, 10.0));
        let one = Params {
            points: vec![Xy::new(0.0, 0.0)],
            closed: false,
            handles: vec![],
        };
        assert!(rejection::<DrawCurve>(&one).contains("2 points"));
    }
}
