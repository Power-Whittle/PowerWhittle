//! The shapes a tool works against rather than on (Trim Objects' boundary, Mirror's line,
//! Distort Object's curve, the rails of a sweep): by default the one picked last (the rails:
//! first), drawn magenta while the tool's form is open. **Choose** in the form picks another
//! with a click in the 2D view; the one it replaces is worked on like the rest. Closing the
//! form forgets the choice, so every tool starts from pick order again.

use super::CutCraftApp;
use eframe::egui;
use powerwhittle_core::Change;
use powerwhittle_core::document::EntityId;
use powerwhittle_core::geometry::Point;
use powerwhittle_i18n::tr;

impl CutCraftApp {
    /// The shapes the open form's tool works against, in order; none without a form or for a
    /// tool that works against none.
    pub(super) fn form_references(&self) -> Vec<EntityId> {
        let Some(form) = &self.form else {
            return Vec::new();
        };
        self.registry
            .get(form.id)
            .map_or_else(Vec::new, |c| c.references(&self.doc, &form.params))
    }

    /// The form's line saying which shape the tool works against, with Choose beside it.
    pub(super) fn reference_choice(&mut self, ui: &mut egui::Ui) {
        if self.form.is_none() {
            // the Constraints drop-down's Choose goes on without a form
            if !self.keep_rule_reference {
                self.choosing_reference = None;
            }
            return;
        }
        let references = self.form_references();
        if references.is_empty() && self.choosing_reference.is_none() {
            return;
        }
        let picked_first = self.doc.selection.iter().next() == references.first()
            && self.doc.selection.len() > references.len();
        let text = if self.choosing_reference.is_some() {
            tr!("form-reference-choosing")
        } else if !self.doc.selection.marks().is_empty() {
            tr!("form-reference-chosen")
        } else if picked_first {
            tr!("form-reference-picked-first")
        } else {
            tr!("form-reference-picked-last")
        };
        ui.horizontal_wrapped(|ui| {
            ui.label(text);
            let choosing = self.choosing_reference.is_some();
            let button = ui
                .selectable_label(choosing, tr!("form-choose-reference"))
                .on_hover_text(tr!("form-choose-reference-hover"));
            if button.clicked() {
                if choosing {
                    self.choosing_reference = None;
                } else {
                    self.start_choosing(references.len().max(1));
                }
            }
        });
        if self.choosing_reference.is_some() && ui.input(|i| i.key_pressed(egui::Key::Escape)) {
            self.choosing_reference = None;
        }
    }

    /// Choose pressed: the next `count` clicks pick the shapes to work against, afresh.
    pub(super) fn start_choosing(&mut self, count: usize) {
        self.doc.selection.clear_marks();
        self.choosing_reference = Some(count);
        self.status.set_message(&tr!("status-choose-reference"));
    }

    /// A click in the 2D view while choosing: the vector under `at` becomes the next shape
    /// the tool works against (selected with its group first if it wasn't); a click on
    /// nothing stops choosing.
    pub(super) fn choose_click(&mut self, at: Point, tolerance: f64) {
        let pick = |p| self.doc.pick(p, tolerance);
        let Some(id) = self.wrap().map_or_else(|| pick(at), |w| w.pick(at, pick)) else {
            self.choosing_reference = None;
            return;
        };
        let mut c = Change::builder(&self.doc);
        if !self.doc.selection.contains(&id) {
            let members = self.picked_with(id);
            c.select(self.doc.selection.iter().copied().chain(members));
        }
        if self.doc.selection.mark_number(id).is_none() {
            c.toggle_mark(id);
        }
        self.doc
            .apply(&c.finish())
            .expect("picked ids come from the document");
        let chosen = self.doc.selection.marks().len();
        self.status
            .set_message(&tr!("status-reference-chosen", number = chosen));
        if self
            .choosing_reference
            .is_some_and(|wanted| chosen >= wanted)
        {
            self.choosing_reference = None;
        }
    }

    /// With no form open, no choice is kept: every tool starts from pick order again.
    pub(super) fn forget_chosen_references(&mut self) {
        if self.form.is_none() && !self.keep_rule_reference {
            self.choosing_reference = None;
            if !self.doc.selection.marks().is_empty() {
                self.doc.selection.clear_marks();
            }
        }
    }
}
