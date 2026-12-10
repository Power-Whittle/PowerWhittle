//! What holding Ctrl, Alt or Shift does where the pointer is on the drawing, said in the status
//! bar while they are held ([`powerwhittle_bug_report::hint::offer_held`]): drawing a box from its
//! centre or square, spacing letters, and the selection's handles. A tool form's Close says
//! its own ([`super::form_panel`]).

use super::{CutCraftApp, Handle, Point, ViewTool, egui};
use crate::shortcut::keys_text;
use egui::Modifiers;
use powerwhittle_bug_report::hint::offer_held;
use powerwhittle_i18n::tr;

/// The drawing tools whose drag Alt starts from the centre and Shift keeps square.
const BOX_DRAWN: [&str; 2] = ["draw_rectangle", "draw_ellipse"];

/// Offers `key` (a Fluent message taking `$keys`) for holding `keys`.
fn offer(ctx: &egui::Context, keys: Modifiers, key: &str) {
    offer_held(ctx, keys, &tr!(key, keys = keys_text(keys)));
}

/// What Alt and Shift do to a curve handle being dragged out or moved.
fn offer_bezier_keys(ctx: &egui::Context) {
    offer(ctx, Modifiers::ALT, "held-keys-handle-alone");
    offer_held(
        ctx,
        Modifiers::SHIFT,
        &tr!(
            "held-keys-handle-step",
            keys = keys_text(Modifiers::SHIFT),
            step = format!("{}", crate::clicked_shape::HANDLE_STEP)
        ),
    );
}

impl CutCraftApp {
    /// What the keys held would do at `at` on the drawing (`None` off it), offered for the
    /// status bar.
    pub(super) fn offer_held_keys(&self, ctx: &egui::Context, at: Option<Point>, reach: f64) {
        let Some(at) = at else {
            return;
        };
        match self.drawing_tool() {
            Some(id) if BOX_DRAWN.contains(&id) => {
                offer(ctx, Modifiers::ALT, "held-keys-from-centre");
                offer(ctx, Modifiers::SHIFT, "held-keys-square");
                offer(
                    ctx,
                    Modifiers::SHIFT | Modifiers::ALT,
                    "held-keys-square-from-centre",
                );
                offer(ctx, Modifiers::COMMAND, "held-keys-snap-flip");
            }
            Some("draw_text") => {
                offer(ctx, Modifiers::SHIFT, "held-keys-text-apart");
                offer(ctx, Modifiers::COMMAND, "held-keys-text-more");
                offer(ctx, Modifiers::ALT, "held-keys-text-every-pair");
            }
            Some("draw_curve") => {
                offer_bezier_keys(ctx);
                offer(ctx, Modifiers::COMMAND, "held-keys-snap-flip");
            }
            Some(_) => offer(ctx, Modifiers::COMMAND, "held-keys-snap-flip"),
            None if matches!(self.view_tool, None | Some(ViewTool::Transform)) => {
                self.offer_handle_keys(ctx, at, reach);
            }
            None if self.view_tool == Some(ViewTool::NodeEdit)
                && self.nearest_handle(at).is_some_and(|d| d <= reach) =>
            {
                offer_bezier_keys(ctx);
            }
            // Alt only changes a curve's drag, and only while the handles across its nodes
            // would otherwise turn
            None if self.view_tool == Some(ViewTool::NodeEdit)
                && self.options.keep_bezier_tangency
                && self.curve_grab(at, reach) =>
            {
                offer(ctx, Modifiers::ALT, "held-keys-span-alone");
            }
            None => {}
        }
    }

    /// What the keys held do to a drag from the selection's handle at `at`, if one is there.
    fn offer_handle_keys(&self, ctx: &egui::Context, at: Point, reach: f64) {
        let Some(handle) = self.handle_at(at, reach) else {
            return;
        };
        match handle {
            Handle::Scale { .. } => {
                offer(ctx, Modifiers::ALT, "held-keys-scale-centre");
                offer(ctx, Modifiers::SHIFT, "held-keys-scale-proportion");
                offer(ctx, Modifiers::COMMAND, "held-keys-scale-proportion");
            }
            Handle::Rotate { .. } => {
                let steps = self.options.snapping.steps();
                for (keys, step) in [
                    (Modifiers::SHIFT, steps.shift),
                    (Modifiers::COMMAND, steps.fine),
                ] {
                    if step > 0.0 {
                        let words = tr!(
                            "held-keys-rotate-step",
                            keys = keys_text(keys),
                            step = format!("{step}")
                        );
                        offer_held(ctx, keys, &words);
                    }
                }
            }
            Handle::Move => {
                offer(ctx, Modifiers::SHIFT, "held-keys-move-axis");
            }
        }
    }
}
