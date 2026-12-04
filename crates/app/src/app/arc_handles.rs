//! A selected arc's own handles (Matthew, 2026-12-04: arcs are not polylines): in select
//! mode a lone arc shows its start, its end and a bend handle half way round it instead of
//! the box. Dragging one redraws the arc live and snaps as drawing does; dropping it
//! reshapes the arc through the three points (the other two staying put).

use super::views::SELECTION_HANDLE_SHARE;
use super::{Canvas, Change, CutCraftApp, Drag, EntityId, Path, Point, egui};
use powerwhittle_core::geometry::Segment;

/// One of an arc's handles.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum ArcGrip {
    Start,
    End,
    Bend,
}

/// Where `path`'s handles are, when it is one arc: its start, its end, and the point half
/// way round it.
pub(super) fn grips(path: &Path) -> Option<[Point; 3]> {
    let (false, [Segment::Arc { to, center, ccw }]) = (path.closed, &path.segments[..]) else {
        return None;
    };
    let angle = |p: Point| (p.y - center.y).atan2(p.x - center.x);
    let (from, until) = (angle(path.start), angle(*to));
    let turn = std::f64::consts::TAU;
    let sweep = if *ccw {
        (until - from).rem_euclid(turn)
    } else {
        -(from - until).rem_euclid(turn)
    };
    let half = from + sweep / 2.0;
    let radius = center.distance(path.start);
    let bend = Point::new(
        center.x + radius * half.cos(),
        center.y + radius * half.sin(),
    );
    Some([path.start, *to, bend])
}

/// `path` (one arc) with `grip` moved to `to`, through the other two as they were; none when
/// the three fall in a line.
pub(super) fn reshaped(path: &Path, grip: ArcGrip, to: Point) -> Option<Path> {
    let [mut start, mut end, mut bend] = grips(path)?;
    match grip {
        ArcGrip::Start => start = to,
        ArcGrip::End => end = to,
        ArcGrip::Bend => bend = to,
    }
    let p = cmd_draw_arc::through(start, end, bend)?;
    let arc = cmd_draw_arc::path(&p);
    // the arc keeps its own way round: it begins where it began
    let ends_swapped = arc.start.distance(start) > arc.start.distance(end);
    Some(if ends_swapped { arc.reversed() } else { arc })
}

impl CutCraftApp {
    /// The lone arc selected in select mode, whose own handles show instead of the box.
    pub(super) fn selected_arc(&self) -> Option<(EntityId, &Path)> {
        // Transform (and every other view tool) keeps the box
        if !self.modes().handled
            || !self.doc.selected_components.is_empty()
            || !self.doc.selected_bitmaps.is_empty()
        {
            return None;
        }
        let mut ids = self.doc.selection.iter();
        let (Some(&id), None) = (ids.next(), ids.next()) else {
            return None;
        };
        let path = self.doc.vectors.get(&id)?;
        grips(path).map(|_| (id, path))
    }

    /// The selected arc's handle at `at` (within `reach`), the nearest if two are.
    pub(super) fn arc_grip_at(&self, at: Point, reach: f64) -> Option<ArcGrip> {
        let (_, path) = self.selected_arc()?;
        let points = grips(path)?;
        [ArcGrip::Start, ArcGrip::End, ArcGrip::Bend]
            .into_iter()
            .zip(points)
            .map(|(grip, p)| (grip, p.distance(at)))
            .filter(|&(_, d)| d <= reach)
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|(grip, _)| grip)
    }

    /// The selected arc as a drag from one of its handles would leave it.
    pub(super) fn arc_grip_drag(&self, drag: Drag, reach: f64) -> Option<Path> {
        let grip = self.arc_grip_at(drag.start, reach)?;
        let (_, path) = self.selected_arc()?;
        reshaped(path, grip, drag.end)
    }

    /// A drag from one of the selected arc's handles dropped: the arc reshaped (one undo).
    /// Whether the drag was one.
    pub(super) fn drop_arc_grip(&mut self, drag: Drag, reach: f64) -> bool {
        let Some((id, _)) = self.selected_arc() else {
            return false;
        };
        let Some(after) = self.arc_grip_drag(drag, reach) else {
            return self.arc_grip_at(drag.start, reach).is_some();
        };
        let mut c = Change::builder(&self.doc);
        c.replace(id, after);
        c.select([id]);
        self.record(Ok(c.finish()), &t!("Reshaped the arc"));
        true
    }

    /// The selected arc's handles: squares on its ends, a circle on its bend.
    pub(super) fn paint_arc_grips(&self, ui: &egui::Ui, canvas: &Canvas) {
        let Some(points) = self.selected_arc().and_then(|(_, path)| grips(path)) else {
            return;
        };
        let painter = ui.painter_at(canvas.area);
        let visuals = ui.visuals();
        let stroke = visuals.selection.stroke;
        let half = ui.spacing().interact_size.y * SELECTION_HANDLE_SHARE / 2.0;
        let [start, end, bend] = points.map(|p| canvas.transform.to_screen(p));
        for at in [start, end] {
            let square = egui::Rect::from_center_size(at, egui::vec2(half, half) * 2.0);
            painter.rect_filled(square, 0.0, visuals.extreme_bg_color);
            painter.rect_stroke(square, 0, stroke, egui::StrokeKind::Middle);
        }
        painter.circle(bend, half, visuals.extreme_bg_color, stroke);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn arc() -> Path {
        // a half circle over the top, from (20, 0) round to (0, 0)
        Path {
            start: Point::new(20.0, 0.0),
            segments: vec![Segment::Arc {
                to: Point::new(0.0, 0.0),
                center: Point::new(10.0, 0.0),
                ccw: true,
            }],
            closed: false,
        }
    }

    #[test]
    fn an_arcs_handles_are_its_ends_and_the_middle_of_its_curve() {
        let [start, end, bend] = grips(&arc()).unwrap();
        assert_eq!((start, end), (Point::new(20.0, 0.0), Point::new(0.0, 0.0)));
        assert!(bend.distance(Point::new(10.0, 10.0)) < 1e-9, "{bend:?}");
        let line = Path::polyline(&[Point::ZERO, Point::new(1.0, 0.0)], false);
        assert!(grips(&line).is_none(), "a line has none");
    }

    #[test]
    fn moving_a_handle_redraws_the_arc_through_the_other_two() {
        // the bend pulled up: a taller arc on the same ends
        let taller = reshaped(&arc(), ArcGrip::Bend, Point::new(10.0, 15.0)).unwrap();
        let [s, e, b] = grips(&taller).unwrap();
        assert!(s.distance(Point::new(20.0, 0.0)) < 1e-9 && e.distance(Point::ZERO) < 1e-9);
        assert!(b.distance(Point::new(10.0, 15.0)) < 1e-9, "{b:?}");
        // an end moved: it begins at the new place, still through the old bend
        let longer = reshaped(&arc(), ArcGrip::Start, Point::new(18.0, 6.0)).unwrap();
        assert!(
            longer.start.distance(Point::new(18.0, 6.0)) < 1e-9,
            "{longer:?}"
        );
        assert!(
            reshaped(&arc(), ArcGrip::Bend, Point::new(30.0, 0.0)).is_none(),
            "in line"
        );
    }
}
