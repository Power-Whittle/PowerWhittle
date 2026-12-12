//! A solid 2D preview's cuts, each as wide as the bit cuts at its depth (#1040).

use super::{Pos2, Rect, Runs, Shape, Stroke, egui};

/// A toolpath's cuts as [`Runs`] of one width each, to the quarter point: a solid preview's
/// V-bit cuts are as wide as it cuts at each depth (#1040).
pub(super) struct WidthRuns {
    view: Rect,
    room: usize,
    used: usize,
    by_width: std::collections::BTreeMap<u32, Runs>,
    /// The width being drawn, in quarter points.
    width: Option<u32>,
}

impl WidthRuns {
    pub(super) fn new(view: Rect, room: usize) -> Self {
        let by_width = std::collections::BTreeMap::new();
        Self {
            view,
            room,
            used: 0,
            by_width,
            width: None,
        }
    }

    /// A cut `width` points wide from `start` to `to`; a new width starts a new line.
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "a width on screen in quarter points: small and never below zero"
    )]
    pub(super) fn line(&mut self, width: f32, start: Pos2, to: Pos2) {
        let w = (width.max(0.0) * 4.0).round() as u32;
        if self.width != Some(w) {
            self.gap();
        }
        self.width = Some(w);
        let left = self.room.saturating_sub(self.used);
        let view = self.view;
        let runs = self
            .by_width
            .entry(w)
            .or_insert_with(|| Runs::new(view, left));
        let before = runs.used();
        runs.line(start, to);
        self.used += runs.used() - before;
    }

    /// The cuts stop: the next one starts a new line.
    pub(super) fn gap(&mut self) {
        if let Some(runs) = self.width.take().and_then(|w| self.by_width.get_mut(&w)) {
            runs.gap();
        }
    }

    pub(super) fn used(&self) -> usize {
        self.used
    }

    /// The lines, each as wide as its cuts, in `colour`.
    #[expect(clippy::cast_precision_loss, reason = "a width in quarter points")]
    pub(super) fn finish(self, colour: egui::Color32) -> Vec<Shape> {
        let mut lines = vec![];
        for (w, runs) in self.by_width {
            let cut = Stroke::new(w as f32 / 4.0, colour);
            lines.extend(runs.finish().into_iter().map(|run| Shape::line(run, cut)));
        }
        lines
    }
}

/// How wide (mm) `tool` cuts on a move from height `was` to `to` (from the material
/// surface): a V-bit or ball nose only as wide as it reaches at the move's middle depth,
/// nothing above the surface; a flat bit its whole width.
pub(super) fn cut_width(tool: &powerwhittle_core::toolpath::Tool, was: f64, to: f64) -> f64 {
    let depth = -(was + to) / 2.0;
    if depth <= 0.0 && !tool.shape.is_flat() {
        return 0.0;
    }
    2.0 * tool.reach_below(depth)
}
