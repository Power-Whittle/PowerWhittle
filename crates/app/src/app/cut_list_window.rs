//! Gadgets ▸ Cut List Optimizer: its window, its settings window, and what they ask for. The
//! cut list is edited as a copy and kept with the job (one Undo step) once nothing is being
//! typed; the add-on's settings are kept with the options.

use super::{CutCraftApp, egui};
use crate::clo::{self, area_editor, plan::Plan, window};
use powerwhittle_core::Change;
use powerwhittle_core::cut_list::{AddPieces, CutList, CutPiece, CutSettings};
use powerwhittle_i18n::tr;

/// The window's state while PowerWhittle runs.
#[derive(Default)]
pub(super) struct CutListWindow {
    pub(super) open: bool,
    view: window::View,
    /// The cut list being edited; `None` until the window first shows.
    draft: Option<CutList>,
    /// The job's cut list when `draft` was last kept: a job's that differs was changed
    /// elsewhere (Undo, another job opened), and the window shows it instead.
    seen: Option<CutList>,
    plan: Option<Plan>,
    /// What the plan was made from.
    planned_for: Option<(CutList, CutSettings)>,
    running: Option<(clo::Running, CutList, CutSettings)>,
    error: Option<String>,
    /// The Settings window's changes not applied yet, while it is open.
    settings: Option<CutSettings>,
    /// The Photo & Areas window, while it is open.
    areas: Option<area_editor::Editor>,
}

#[cfg(test)]
impl CutListWindow {
    /// Opens Photo & Areas on the stock `id`, as its line's button does.
    pub(super) fn open_areas(&mut self, id: &str) {
        self.areas = Some(area_editor::Editor::new(id.to_owned()));
    }
}

impl CutCraftApp {
    /// The bit the CNC parts are spaced by: the job's first Profile toolpath's, else 1/4 in.
    fn clo_bit(&self) -> f64 {
        self.doc
            .toolpaths
            .values()
            .find(|t| t.strategy.contains("profile"))
            .map_or(clo::DEFAULT_BIT, |t| t.tool.diameter)
    }

    /// The units the Cut List Optimizer shows lengths in: its own choice, or the job's.
    fn clo_units(&self) -> powerwhittle_core::document::Units {
        self.options
            .cut_list_optimizer
            .units
            .resolve(self.doc.job.units)
    }

    /// The active machine's bed, mm, when it gives one.
    fn clo_bed(&self) -> Option<(f64, f64)> {
        self.machines
            .active()
            .map(|m| (m.width, m.height))
            .filter(|(w, h)| *w > 0.0 && *h > 0.0)
    }

    pub(super) fn cut_list_window(&mut self, ctx: &egui::Context) {
        if !self.clo.open {
            self.clo.draft = None;
            self.clo.seen = None;
            return;
        }
        self.clo_take_answer();
        let mut list = match (self.clo.draft.take(), &self.clo.seen) {
            (Some(draft), Some(seen)) if *seen == self.doc.cut_list => draft,
            _ => self.doc.cut_list.clone(),
        };
        let mut settings = self.options.cut_list_optimizer.clone();
        let installed = self.addons.dir().and_then(clo::find).is_some();
        let (bit, bed, units) = (self.clo_bit(), self.clo_bed(), self.clo_units());
        let out_of_date = self.clo.planned_for.as_ref().is_some_and(|(l, s)| {
            (&l.pieces, &l.stock) != (&list.pieces, &list.stock) || *s != settings
        });
        let mut open = true;
        let mut asks = Vec::new();
        let size = super::settings::compact_dialog_size(ctx, egui::vec2(70.0, 40.0));
        powerwhittle_bug_report::dialog_with_panels(
            ctx,
            egui::Id::unique("cut_list_optimizer"),
            &tr!("clo-window-title"),
            size,
            &mut open,
            |ui| {
                asks = window::show(
                    ui,
                    &mut self.clo.view,
                    window::Shown {
                        list: &mut list,
                        settings: &mut settings,
                        plan: self.clo.plan.as_ref(),
                        out_of_date,
                        busy: self.clo.running.is_some(),
                        error: self.clo.error.as_deref(),
                        installed,
                        bed,
                        bit,
                        units,
                    },
                );
            },
        );
        self.clo.open = open;
        for ask in &asks {
            match ask {
                window::Ask::Areas(i) => {
                    if let Some(s) = list.stock.get(*i) {
                        self.clo.areas = Some(area_editor::Editor::new(s.id.clone()));
                    }
                }
                window::Ask::SlabFromPhoto(i) => {
                    if let Some(s) = list.stock.get(*i) {
                        let mut ed = area_editor::Editor::new(s.id.clone());
                        ed.mode = area_editor::Mode::Slab;
                        self.clo_load_photo(&mut ed, &mut list);
                        self.clo.areas = Some(ed);
                    }
                }
                _ => {}
            }
        }
        self.cut_list_areas_window(ctx, &mut list, settings.area_margin);
        if settings != self.options.cut_list_optimizer {
            self.options.cut_list_optimizer = settings;
            self.save_options();
        }
        // kept with the job once nothing is being typed: one Undo step per edit, not per key
        if list != self.doc.cut_list && !ctx.egui_wants_keyboard_input() {
            let mut c = Change::builder(&self.doc);
            c.set_cut_list(list.clone());
            self.record(Ok(c.finish()), &tr!("clo-changed"));
        }
        self.clo.seen = Some(self.doc.cut_list.clone());
        self.clo.draft = Some(list);
        for ask in asks {
            self.clo_ask(ctx, ask);
        }
        self.cut_list_settings_window(ctx);
    }

    fn clo_ask(&mut self, ctx: &egui::Context, ask: window::Ask) {
        match ask {
            window::Ask::Optimize => self.clo_optimize(ctx),
            window::Ask::AddSelected => self.clo_add_selected(),
            window::Ask::ImportCsv => self.clo_import_csv(),
            window::Ask::Install => {
                if let Some(official) = powerwhittle_updater::addon::OFFICIAL
                    .iter()
                    .find(|a| a.id == clo::ADDON_ID)
                {
                    self.addons.install_from(ctx, official.repo);
                }
            }
            window::Ask::Settings => {
                self.clo.settings = Some(self.options.cut_list_optimizer.clone());
            }
            window::Ask::SendToJob => self.clo_send(),
            window::Ask::PrintPlan => self.clo_print(),
            window::Ask::ExportCsv => self.clo_export_csv(),
            // opened where the cut list being edited is at hand
            window::Ask::Areas(_) | window::Ask::SlabFromPhoto(_) => {}
            window::Ask::ShowOnCanvas(id) => {
                let id = powerwhittle_core::document::EntityId(id);
                if self.doc.vectors.contains_key(&id) {
                    self.select([id], false);
                }
            }
        }
    }

    /// The Photo & Areas window for one stock sheet of `list`, the cut list being edited.
    fn cut_list_areas_window(&mut self, ctx: &egui::Context, list: &mut CutList, margin: f64) {
        let Some(mut ed) = self.clo.areas.take() else {
            return;
        };
        let units = self.clo_units();
        let title = list
            .stock
            .iter()
            .find(|s| s.id == ed.stock)
            .map_or_else(String::new, |s| s.title(units));
        let mut open = true;
        let size = super::settings::compact_dialog_size(ctx, egui::vec2(80.0, 50.0));
        let asks = powerwhittle_bug_report::dialog_with_panels(
            ctx,
            egui::Id::unique("clo-photo-and-areas"),
            &tr!("clo-areas-title", stock = title),
            size,
            &mut open,
            |ui| area_editor::show(ui, &mut ed, list, units, margin),
        )
        .flatten();
        // the line is gone (removed, or Undo) or the window closed
        let Some(asks) = asks else {
            if open && list.stock.iter().any(|s| s.id == ed.stock) {
                self.clo.areas = Some(ed);
            }
            return;
        };
        for ask in asks {
            match ask {
                area_editor::Ask::LoadPhoto => self.clo_load_photo(&mut ed, list),
            }
        }
        if open {
            self.clo.areas = Some(ed);
        }
    }

    /// Load Photo…: a photo of the editor's sheet, which gets a line of its own.
    fn clo_load_photo(&mut self, ed: &mut area_editor::Editor, list: &mut CutList) {
        let Some(i) = list.stock.iter().position(|s| s.id == ed.stock) else {
            return;
        };
        let Some(path) =
            super::filtered_dialog(super::Dialog::SheetPhoto, &self.registry).pick_file()
        else {
            return;
        };
        match std::fs::read(&path)
            .map_err(|e| e.to_string())
            .and_then(|bytes| clo::photo::load(&bytes))
        {
            Ok(photo) => {
                let i = list.own_sheet(i);
                let s = &mut list.stock[i];
                s.photo = Some(photo);
                ed.stock.clone_from(&s.id);
                if s.slab.is_some() {
                    // a slab's edge is found on its new photo straight away
                    ed.mode = area_editor::Mode::Slab;
                    if let Some(slab) = &mut s.slab {
                        slab.edge.clear();
                        slab.accepted = false;
                        slab.measure = None;
                    }
                    ed.slab.error = clo::slab_editor::find(s).err();
                } else {
                    ed.mode = area_editor::Mode::Pins;
                }
            }
            Err(e) => self
                .status
                .set_message(&tr!("clo-photo-not-read", reason = e)),
        }
    }

    fn clo_optimize(&mut self, ctx: &egui::Context) {
        let Some(program) = self.addons.dir().and_then(clo::find) else {
            self.clo.error = Some(tr!("clo-warn-not-installed"));
            return;
        };
        // an unsigned add-on's program is asked about before it first runs
        if !self.may_run_add_on(clo::ADDON_ID, "The Cut List Optimizer add-on", &program) {
            return;
        }
        let list = self
            .clo
            .draft
            .clone()
            .unwrap_or_else(|| self.doc.cut_list.clone());
        let settings = self.options.cut_list_optimizer.clone();
        let request = clo::request(&list, &settings, self.clo_bit(), self.clo_bed());
        match clo::Running::start(program, request, ctx) {
            Ok(running) => {
                self.clo.error = None;
                self.clo.running = Some((running, list, settings));
            }
            Err(e) => self.clo.error = Some(e),
        }
    }

    /// Takes the add-on's answer once it comes.
    fn clo_take_answer(&mut self) {
        let Some((running, ..)) = &self.clo.running else {
            return;
        };
        let Some(answer) = running.answer() else {
            return;
        };
        let (_, list, settings) = self.clo.running.take().expect("checked above");
        match answer {
            Ok(plan) if clo::missed_areas(&list, &plan) => {
                self.clo.error = Some(tr!("clo-warn-update-for-areas"));
            }
            Ok(plan) => {
                let straight_away = settings.add_pieces == AddPieces::StraightAway;
                self.clo.plan = Some(plan);
                self.clo.planned_for = Some((list, settings));
                self.clo.error = None;
                // Straight away: each new plan goes into the drawing without Send to Job
                if straight_away {
                    self.clo_send();
                }
            }
            Err(e) => self.clo.error = Some(e),
        }
    }

    /// Send to Job: the plan's sheets into the job, as one Undo step.
    fn clo_send(&mut self) {
        let Some(plan) = &self.clo.plan else {
            return;
        };
        let list = self
            .clo
            .draft
            .clone()
            .unwrap_or_else(|| self.doc.cut_list.clone());
        match clo::send::send(&self.doc, &list, plan) {
            Ok(change) => {
                self.record(Ok(change), &tr!("clo-sent"));
                // the job now remembers the sheets sent: the window shows that list
                self.clo.draft = Some(self.doc.cut_list.clone());
                self.clo.seen = Some(self.doc.cut_list.clone());
                self.clo.error = None;
            }
            Err(e) => self.clo.error = Some(e),
        }
    }

    /// Print Plan: the plan as a page in the Job Sheet's style, opened in the web browser.
    fn clo_print(&mut self) {
        let Some(plan) = &self.clo.plan else {
            return;
        };
        let mut list = self
            .clo
            .draft
            .clone()
            .unwrap_or_else(|| self.doc.cut_list.clone());
        list.plan = Some(plan.clone());
        let html =
            fmt_create_job_sheet::cut_list_page(&list, self.clo_units(), &self.options.job_sheet);
        let path = std::env::temp_dir().join("powerwhittle-cut-list.html");
        let opened = powerwhittle_core::file::write_atomic(&path, html.as_bytes())
            .map_err(|e| format!("{}: {e}", path.display()))
            .and_then(|()| {
                super::on_the_desktop();
                super::files::show_folder(&path).map_err(|e| e.to_string())
            });
        match opened {
            Ok(()) => self.status.set_message(&tr!("clo-printed")),
            Err(e) => self.clo.error = Some(e),
        }
    }

    /// Export CSV…: every placed piece, a line each.
    fn clo_export_csv(&mut self) {
        let Some(plan) = &self.clo.plan else {
            return;
        };
        let list = self
            .clo
            .draft
            .clone()
            .unwrap_or_else(|| self.doc.cut_list.clone());
        let csv = clo::plan_csv(&list, plan, self.clo_units());
        let Some(path) =
            super::filtered_dialog(super::Dialog::Export("cut_list"), &self.registry).save_file()
        else {
            return;
        };
        match powerwhittle_core::file::write_atomic(&path, csv.as_bytes()) {
            Ok(()) => self
                .status
                .set_message(&tr!("clo-exported", file = path.display().to_string())),
            Err(e) => self.clo.error = Some(format!("{}: {e}", path.display())),
        }
    }

    /// Add Selected Shapes: each part among the picked vectors becomes a piece, linked to it.
    fn clo_add_selected(&mut self) {
        let picked: std::collections::BTreeSet<_> = self.doc.selection.iter().copied().collect();
        if picked.is_empty() {
            self.status.set_message(&tr!("clo-nothing-selected"));
            return;
        }
        let ids: Vec<_> = picked.iter().copied().collect();
        let thickness = self.doc.job.thickness;
        let mut list = self
            .clo
            .draft
            .clone()
            .unwrap_or_else(|| self.doc.cut_list.clone());
        for (vectors, bounds) in fmt_cut_list::clusters(&self.doc, &ids) {
            let Some(&first) = vectors.first() else {
                continue;
            };
            if list.pieces.iter().any(|p| p.shape == Some(first.0)) {
                continue;
            }
            let size = bounds.size();
            let name = vectors
                .iter()
                .find_map(|&id| self.doc.part_name(id))
                .map_or_else(
                    || tr!("clo-new-piece-name", number = list.pieces.len() + 1),
                    str::to_owned,
                );
            let shaped =
                vectors.len() > 1 || !self.doc.vectors.get(&first).is_some_and(is_rectangle);
            let id = list.new_id("p");
            list.pieces.push(CutPiece {
                id,
                name,
                length: size.x.max(size.y),
                width: size.x.min(size.y),
                thickness,
                shaped,
                shape: Some(first.0),
                ..CutPiece::default()
            });
        }
        self.clo.draft = Some(list);
    }

    /// Import CSV…: the same lists Import Cut List reads (name, length, width, quantity,
    /// material), added as pieces.
    fn clo_import_csv(&mut self) {
        let Some(path) =
            super::filtered_dialog(super::Dialog::ImportCutList, &self.registry).pick_file()
        else {
            return;
        };
        let read = std::fs::read_to_string(&path)
            .map_err(|e| e.to_string())
            .and_then(|text| fmt_cut_list::read(&text, self.clo_units()));
        match read {
            Ok(entries) => {
                let mut list = self
                    .clo
                    .draft
                    .clone()
                    .unwrap_or_else(|| self.doc.cut_list.clone());
                for e in entries {
                    let id = list.new_id("p");
                    list.pieces.push(CutPiece {
                        id,
                        name: e.name,
                        qty: e.quantity.max(1),
                        length: e.length,
                        width: e.width,
                        material: e.material,
                        ..CutPiece::default()
                    });
                }
                self.clo.draft = Some(list);
            }
            Err(e) => self.clo.error = Some(e),
        }
    }

    /// The add-on's settings, with Apply, Cancel and Close.
    fn cut_list_settings_window(&mut self, ctx: &egui::Context) {
        let Some(mut draft) = self.clo.settings.take() else {
            return;
        };
        let mut open = true;
        let (units, bit) = (self.clo_units(), self.clo_bit());
        let dirty = draft != self.options.cut_list_optimizer;
        let mut pressed = None;
        let size = super::settings::compact_dialog_size(ctx, egui::vec2(32.0, 20.0));
        powerwhittle_bug_report::dialog(
            ctx,
            egui::Id::unique("cut_list_optimizer_settings"),
            &tr!("clo-settings-title"),
            size,
            &mut open,
            |ui| {
                window::settings_form(ui, &mut draft, units, bit);
                ui.separator();
                ui.horizontal(|ui| {
                    if ui
                        .add_enabled(dirty, egui::Button::new(tr!("clo-apply")))
                        .clicked()
                    {
                        pressed = Some(true);
                    }
                    if ui.button(tr!("clo-cancel")).clicked() {
                        pressed = Some(false);
                    }
                    if ui.button(tr!("clo-close")).clicked() {
                        pressed = Some(dirty);
                    }
                });
            },
        );
        match pressed {
            Some(apply) => {
                if apply {
                    self.options.cut_list_optimizer = draft;
                    self.save_options();
                }
            }
            None if open => self.clo.settings = Some(draft),
            None => {}
        }
    }
}

/// A closed path of four straight sides at right angles.
fn is_rectangle(path: &powerwhittle_core::geometry::Path) -> bool {
    let Some(corners) = path.corners() else {
        return false;
    };
    corners.len() == 4
        && (0..4).all(|i| {
            let at = corners[i];
            let next = corners[(i + 1) % 4] - at;
            let last = corners[(i + 3) % 4] - at;
            next.dot(last).abs() <= 1e-6 * next.length() * last.length()
        })
}

#[cfg(test)]
mod tests {
    use super::is_rectangle;
    use powerwhittle_core::geometry::{Path, Point};

    #[test]
    fn a_rectangle_is_found_and_a_slanted_shape_is_not() {
        let rect = Path::polyline(
            &[
                Point::new(0.0, 0.0),
                Point::new(100.0, 0.0),
                Point::new(100.0, 50.0),
                Point::new(0.0, 50.0),
            ],
            true,
        );
        assert!(is_rectangle(&rect));
        let slant = Path::polyline(
            &[
                Point::new(0.0, 0.0),
                Point::new(100.0, 0.0),
                Point::new(120.0, 50.0),
                Point::new(0.0, 50.0),
            ],
            true,
        );
        assert!(!is_rectangle(&slant));
        assert!(!is_rectangle(&Path::circle(Point::ZERO, 10.0)));
    }
}
