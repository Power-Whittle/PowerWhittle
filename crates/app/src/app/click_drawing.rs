//! Draw Arc and Draw Curve clicked out in the 2D view ([`crate::clicked_shape`]): their
//! clicks, keys, and making the shape once it is done.

use super::{CutCraftApp, Gesture, Overlay, Point, egui};
use crate::clicked_shape::TOOLS;

impl CutCraftApp {
    /// Whether tool `id` is drawn click by click: Draw Line / Polyline, Arc or Curve.
    pub(super) fn drawn_by_clicks(id: &str) -> bool {
        id == "draw_polyline" || TOOLS.contains(&id)
    }

    /// What the 2D view shows of tool `id`'s clicks so far, on to `pointer`.
    pub(super) fn clicked_view(
        &self,
        id: &str,
        gesture: Option<Gesture>,
        pointer: Option<Point>,
    ) -> Overlay {
        if id == "draw_polyline" {
            self.polyline_view(gesture, pointer)
        } else {
            Overlay::Preview(self.clicked_preview(id, gesture, pointer))
        }
    }

    /// Draw Arc's or Curve's shape as it would be: while a drag with nothing clicked yet
    /// goes on, what the drag makes; else the clicks so far on to `pointer`.
    pub(super) fn clicked_preview(
        &self,
        id: &str,
        gesture: Option<Gesture>,
        pointer: Option<Point>,
    ) -> Vec<powerwhittle_core::geometry::Path> {
        match gesture {
            // a curve's point being pulled out: the curve with it, and its handle
            Some(Gesture::Dragging(drag)) if id == "draw_curve" => {
                let (at, handle) = pulled(drag);
                let mut pulling = self.clicks.clone();
                pulling.pull(at, handle, drag.from_center);
                let back = pulling
                    .handles
                    .last()
                    .and_then(|h| h.before)
                    .map(Point::from);
                let line: Vec<Point> = back.into_iter().chain([at, handle]).collect();
                pulling
                    .preview(id, None)
                    .into_iter()
                    .chain([powerwhittle_core::geometry::Path::polyline(&line, false)])
                    .collect()
            }
            Some(Gesture::Dragging(drag)) if self.clicks.is_empty() => self.preview(id, drag),
            _ => self.clicks.preview(id, pointer),
        }
    }

    /// Keys while Draw Arc or Draw Curve is open: C swaps an arc between three points on it
    /// and its centre; with points clicked, Backspace takes the last back, and a curve is
    /// finished open by Space or Escape and closed by Tab. Another tool forgets the clicks.
    pub(super) fn click_keys(&mut self, ctx: &egui::Context) {
        use egui::{Key, Modifiers};
        let Some(id) = self.drawing_tool().filter(|id| TOOLS.contains(id)) else {
            self.clicks = crate::clicked_shape::Clicks::default();
            return;
        };
        if ctx.egui_wants_keyboard_input() {
            return;
        }
        let key = |k: Key| ctx.input_mut(|i| i.consume_key(Modifiers::NONE, k));
        if id == "draw_arc" && key(Key::C) {
            self.clicks.swap_arc_way();
            self.status
                .set_message(&powerwhittle_i18n::tr!(if self.clicks.centre {
                    "status-arc-by-centre"
                } else {
                    "status-arc-through-points"
                }));
        }
        if self.clicks.is_empty() {
            return;
        }
        if key(Key::Backspace) {
            self.clicks.back();
        }
        if id != "draw_curve" {
            return;
        }
        if key(Key::Tab) {
            self.finish_clicks(true);
        }
        if key(Key::Space) || key(Key::Enter) {
            self.finish_clicks(false);
        }
        // Escape is left for the shortcuts, which then close the form
        if ctx.input(|i| i.key_pressed(Key::Escape)) {
            self.finish_clicks(false);
        }
    }

    /// A click with Draw Arc or Draw Curve: the next point (an arc's third makes it; a
    /// curve's on its first point closes it, a second on its last finishes it open). A
    /// drag with nothing clicked yet draws a half circle or a straight curve across it;
    /// once begun, a drag is taken as a click where it ends.
    pub(super) fn click_gesture(&mut self, id: &'static str, gesture: Option<Gesture>, reach: f64) {
        let at = match gesture {
            Some(Gesture::Click { shift: true, at }) if self.clicks.is_empty() => {
                return self.shift_click_shape(id, at, reach);
            }
            Some(Gesture::Click { at, .. }) => at,
            // a curve's drag places a point with its handle pulled out
            Some(Gesture::Dropped { drag, .. }) if id == "draw_curve" => {
                let (at, handle) = pulled(drag);
                return self.clicks.pull(at, handle, drag.from_center);
            }
            Some(Gesture::Dropped { drag, .. }) if self.clicks.is_empty() => {
                return self.draw(id, drag);
            }
            Some(Gesture::Dropped { drag, .. }) => drag.end,
            _ => return,
        };
        if id == "draw_curve" {
            let near = |p: Option<&powerwhittle_core::geometry::Point>| {
                p.is_some_and(|p| p.distance(at) <= reach)
            };
            let points = &self.clicks.points;
            if points.len() >= 3 && near(points.first()) {
                return self.finish_clicks(true);
            }
            if points.len() >= 2 && near(points.last()) {
                return self.finish_clicks(false);
            }
        }
        if let Some(params) = self.clicks.click(id, at) {
            self.make_clicked(id, &params);
        }
    }

    /// The curve clicked so far made (closed or not), and a new one begun.
    pub(super) fn finish_clicks(&mut self, closed: bool) {
        let clicks = std::mem::take(&mut self.clicks);
        self.clicks.centre = clicks.centre;
        if let Some(params) = clicks.curve(closed) {
            self.make_clicked("draw_curve", &params);
        }
    }

    /// Tool `id`'s shape made with `params`, which its form then shows.
    fn make_clicked(&mut self, id: &'static str, params: &serde_json::Value) {
        if let Some(form) = &mut self.form {
            form.params.clone_from(params);
        }
        if let Err(e) = self.apply(id, params) {
            self.status.set_message(&e);
        }
    }
}

/// Where a drag places a curve's point, and where its handle is pulled to (Shift: turned in
/// steps round the point).
fn pulled(drag: super::Drag) -> (Point, Point) {
    let handle = if drag.constrain {
        crate::clicked_shape::stepped(drag.start, drag.end)
    } else {
        drag.end
    };
    (drag.start, handle)
}
