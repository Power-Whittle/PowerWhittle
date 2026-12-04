//! Draw Arc and Draw Curve clicked out in the 2D view, as Draw Line / Polyline is.
//!
//! An arc takes three clicks: its start, its end, then a point it passes through (or, after
//! C, its centre, its start, then where it stops, counter-clockwise). A curve takes a click
//! for each point it passes through, and is finished as a polyline is: a double-click on
//! its last point, a right-click, Space or Escape leave it open, a click on its first point
//! or Tab close it. The shape drawn so far follows the pointer until then.

use powerwhittle_core::geometry::{Path, Point};
use serde_json::Value;

/// The tools drawn with clicks here.
pub const TOOLS: [&str; 2] = ["draw_arc", "draw_curve"];

/// An arc or curve being clicked out.
#[derive(Clone, Debug, Default)]
pub struct Clicks {
    /// The points clicked so far, in order.
    pub points: Vec<Point>,
    /// An arc by its centre (C swaps), not through three points on it.
    pub centre: bool,
}

impl Clicks {
    pub fn is_empty(&self) -> bool {
        self.points.is_empty()
    }

    /// The arc the clicks so far make with `last` as the third.
    fn arc(&self, last: Point) -> Option<cmd_draw_arc::Params> {
        let &[a, b] = self.points.as_slice() else {
            return None;
        };
        if self.centre {
            cmd_draw_arc::from_centre(a, b, last)
        } else {
            cmd_draw_arc::through(a, b, last)
        }
    }

    /// A click at `at` with tool `id`: the settings to make the shape with once it is
    /// done (an arc's third click), else none and the point is kept.
    pub fn click(&mut self, id: &str, at: Point) -> Option<Value> {
        if id == "draw_arc" && self.points.len() == 2 {
            let arc = self.arc(at)?;
            self.points.clear();
            return Some(serde_json::to_value(arc).expect("arc settings serialise"));
        }
        // a point on the last one adds nothing
        if self.points.last() != Some(&at) {
            self.points.push(at);
        }
        None
    }

    /// The curve's settings, closed or not; none with too few points.
    pub fn curve(&self, closed: bool) -> Option<Value> {
        let enough = if closed { 3 } else { 2 };
        (self.points.len() >= enough).then(|| {
            let points: Vec<_> = self
                .points
                .iter()
                .map(|p| powerwhittle_core::params::Xy::new(p.x, p.y))
                .collect();
            serde_json::json!({ "points": points, "closed": closed })
        })
    }

    /// C: an arc by its centre, or through three points; what was clicked is begun again.
    pub fn swap_arc_way(&mut self) {
        self.centre = !self.centre;
        self.points.clear();
    }

    /// What tool `id` would make were the next click at `pointer`, as the view shows it.
    pub fn preview(&self, id: &str, pointer: Option<Point>) -> Vec<Path> {
        let mut points = self.points.clone();
        points.extend(pointer.filter(|_| !self.is_empty()));
        match (id, &points[..]) {
            ("draw_curve", [_, _, ..]) => vec![cmd_draw_curve::path(&points, false)],
            ("draw_arc", [first, second, last]) => {
                let arc = self.arc(*last).map(|p| cmd_draw_arc::path(&p));
                // round the centre: its radius drawn in too
                let radius = self
                    .centre
                    .then(|| Path::polyline(&[*first, *second], false));
                match arc {
                    Some(arc) => std::iter::once(arc).chain(radius).collect(),
                    None => vec![Path::polyline(&points, false)],
                }
            }
            (_, [_, _, ..]) => vec![Path::polyline(&points, false)],
            _ => vec![],
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn arc_ends(v: &Value) -> (Point, Point) {
        let p: cmd_draw_arc::Params = serde_json::from_value(v.clone()).unwrap();
        let path = cmd_draw_arc::path(&p);
        (path.start, path.segments[0].end())
    }

    #[test]
    fn the_third_click_makes_an_arc_from_the_first_to_the_second() {
        let mut c = Clicks::default();
        assert!(c.click("draw_arc", Point::new(0.0, 0.0)).is_none());
        assert!(c.click("draw_arc", Point::new(20.0, 0.0)).is_none());
        let made = c.click("draw_arc", Point::new(10.0, 10.0)).expect("made");
        let (s, e) = arc_ends(&made);
        let ends = [s, e];
        assert!(ends.iter().any(|p| p.distance(Point::new(0.0, 0.0)) < 1e-9));
        assert!(
            ends.iter()
                .any(|p| p.distance(Point::new(20.0, 0.0)) < 1e-9)
        );
        assert!(c.is_empty(), "ready for the next");
    }

    #[test]
    fn a_third_click_in_line_is_not_an_arc_and_waits_for_another() {
        let mut c = Clicks::default();
        c.click("draw_arc", Point::new(0.0, 0.0));
        c.click("draw_arc", Point::new(20.0, 0.0));
        assert!(c.click("draw_arc", Point::new(40.0, 0.0)).is_none());
        assert_eq!(c.points.len(), 2, "still the start and the end");
    }

    #[test]
    fn with_c_the_clicks_are_the_centre_the_start_and_the_stop() {
        let mut c = Clicks::default();
        c.click("draw_arc", Point::new(5.0, 5.0));
        c.swap_arc_way();
        assert!(c.centre && c.is_empty(), "begun again by its centre");
        c.click("draw_arc", Point::new(0.0, 0.0));
        c.click("draw_arc", Point::new(10.0, 0.0));
        let (s, e) = arc_ends(&c.click("draw_arc", Point::new(0.0, 30.0)).unwrap());
        assert!(s.distance(Point::new(10.0, 0.0)) < 1e-9);
        assert!(e.distance(Point::new(0.0, 10.0)) < 1e-9, "{e:?}");
    }

    #[test]
    fn the_preview_follows_the_pointer() {
        let mut c = Clicks::default();
        assert_eq!(c.preview("draw_arc", Some(Point::new(1.0, 1.0))).len(), 0);
        c.click("draw_arc", Point::new(0.0, 0.0));
        let line = c.preview("draw_arc", Some(Point::new(20.0, 0.0)));
        assert_eq!(line.len(), 1, "a line to the pointer");
        c.click("draw_arc", Point::new(20.0, 0.0));
        let arc = c.preview("draw_arc", Some(Point::new(10.0, 10.0)));
        assert!(matches!(
            arc[0].segments[..],
            [powerwhittle_core::geometry::Segment::Arc { .. }]
        ));
        let mut curve = Clicks::default();
        curve.click("draw_curve", Point::new(0.0, 0.0));
        curve.click("draw_curve", Point::new(10.0, 10.0));
        let shown = curve.preview("draw_curve", Some(Point::new(20.0, 0.0)));
        assert_eq!(shown[0].segments.len(), 2, "on through the pointer");
    }

    #[test]
    fn a_curve_needs_two_points_open_and_three_closed() {
        let mut c = Clicks::default();
        c.click("draw_curve", Point::new(0.0, 0.0));
        assert!(c.curve(false).is_none());
        c.click("draw_curve", Point::new(0.0, 0.0));
        assert_eq!(c.points.len(), 1, "the same point twice is one");
        c.click("draw_curve", Point::new(10.0, 0.0));
        assert!(c.curve(false).is_some() && c.curve(true).is_none());
        c.click("draw_curve", Point::new(5.0, 9.0));
        assert_eq!(
            c.curve(true).unwrap()["points"].as_array().unwrap().len(),
            3
        );
    }
}
