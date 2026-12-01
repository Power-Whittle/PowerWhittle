//! Options ▸ Advanced ▸ YAGNI features ("you aren't gonna need it"): parts of PowerWhittle
//! kept but hidden until switched on ([`crate::options::Yagni`]). A master switch hides them
//! all without forgetting each one's own; under it, Redundant editing tool save and recall:
//! a switch for each drawing tool's saved settings, found by name and grouped as the
//! shortcuts are; and the preview's Close up slider.

use super::CutCraftApp;
use super::shortcut_groups::{Grouping, ShortcutGroup};
use crate::options::Yagni;
use eframe::egui;
use powerwhittle_i18n::tr;
use std::sync::OnceLock;

/// A drawing tool that keeps settings: its id and its group.
pub(super) type Tool = (String, ShortcutGroup);

impl CutCraftApp {
    /// Every drawing tool whose form keeps settings (all but the toolpaths, which always show
    /// theirs), with its group: the tools Redundant editing tool save and recall lists. Worked
    /// out once: the tools never change while PowerWhittle runs.
    pub(super) fn yagni_tools(&self) -> &'static [Tool] {
        static TOOLS: OnceLock<Vec<Tool>> = OnceLock::new();
        TOOLS.get_or_init(|| {
            let grouping = Grouping::new();
            self.registry
                .iter()
                .filter_map(|c| {
                    let fields = crate::form::arrange(crate::form::fields(&c.schema()));
                    let keeps = crate::form::form_tabs::has_defaults(c.id(), &fields)
                        && !crate::form::picks_bits(&fields);
                    keeps.then(|| (c.id().to_owned(), grouping.of(c.id())))
                })
                .collect()
        })
    }

    /// Once, on the first start with the YAGNI switches: the drawing tools that already have
    /// saved settings or a default are switched on (and the master with them), the rest off.
    pub(super) fn first_yagni_look(&mut self) {
        if self.options.yagni.form_saves_looked {
            return;
        }
        let Some(templates) = crate::form_sets::templates() else {
            return;
        };
        let saved = crate::form_sets::saved_forms(&templates);
        let drawing = self.yagni_tools();
        let switched = saved
            .into_iter()
            .filter(|id| drawing.iter().any(|(d, _)| d == id));
        if self.options.yagni.first_look(switched) {
            self.save_options();
        }
    }
}

/// The YAGNI section, under the Advanced settings, for `yagni` as edited; `name` gives a
/// tool's name. The switches as changed, if any was.
pub(super) fn section(
    ui: &mut egui::Ui,
    yagni: &Yagni,
    tools: &[Tool],
    name: &dyn Fn(&str) -> String,
) -> Option<Yagni> {
    let mut edited = yagni.clone();
    ui.add_space(ui.spacing().item_spacing.y * 2.0);
    ui.heading(tr!("yagni-heading"));
    ui.label(tr!("yagni-about"));
    ui.checkbox(&mut edited.on, tr!("yagni-master"))
        .on_hover_text(tr!("yagni-master.tooltip"));
    ui.add_enabled_ui(edited.on, |ui| {
        ui.group(|ui| {
            ui.set_width(ui.available_width());
            ui.strong(tr!("yagni-form-saves"));
            ui.label(tr!("yagni-form-saves-about"));
            if !edited.on {
                ui.weak(tr!("yagni-master-off"));
            }
            tool_switches(ui, &mut edited, tools, name);
        });
        ui.group(|ui| {
            ui.set_width(ui.available_width());
            ui.checkbox(&mut edited.close_up, tr!("yagni-close-up"))
                .on_hover_text(tr!("yagni-close-up.tooltip"));
            ui.label(tr!("yagni-close-up-about"));
        });
    });
    (edited != *yagni).then_some(edited)
}

/// The Find box, All on and All off, and a switch for each tool `tools` lists whose name
/// holds what is typed, under its group's name.
fn tool_switches(
    ui: &mut egui::Ui,
    edited: &mut Yagni,
    tools: &[Tool],
    name: &dyn Fn(&str) -> String,
) {
    let find_id = egui::Id::unique("yagni_find");
    let mut find: String = ui.data(|d| d.get_temp(find_id)).unwrap_or_default();
    ui.horizontal(|ui| {
        ui.add(
            egui::TextEdit::singleline(&mut find)
                .hint_text(tr!("yagni-find-hint"))
                .desired_width(ui.available_width() * 0.5),
        );
        if ui.button(tr!("yagni-all-on")).clicked() {
            edited
                .form_saves
                .extend(tools.iter().map(|(id, _)| id.clone()));
        }
        if ui.button(tr!("yagni-all-off")).clicked() {
            edited.form_saves.clear();
        }
    });
    ui.data_mut(|d| d.insert_temp(find_id, find.clone()));
    let wanted = find.trim().to_lowercase();
    let mut any = false;
    for group in ShortcutGroup::ALL {
        let mut rows: Vec<(String, &str)> = tools
            .iter()
            .filter(|(_, g)| *g == group)
            .map(|(id, _)| (name(id), id.as_str()))
            .filter(|(n, _)| wanted.is_empty() || n.to_lowercase().contains(&wanted))
            .collect();
        if rows.is_empty() {
            continue;
        }
        any = true;
        rows.sort();
        ui.add_space(ui.spacing().item_spacing.y);
        ui.label(egui::RichText::new(tr!(group.key())).strong());
        egui::Grid::new(("yagni_tools", group.key()))
            .num_columns(2)
            .show(ui, |ui| {
                for (i, (label, id)) in rows.iter().enumerate() {
                    let mut on = edited.form_saves.contains(*id);
                    if ui.checkbox(&mut on, label).changed() {
                        if on {
                            edited.form_saves.insert((*id).to_owned());
                        } else {
                            edited.form_saves.remove(*id);
                        }
                    }
                    if i % 2 == 1 {
                        ui.end_row();
                    }
                }
            });
    }
    if !any {
        ui.weak(tr!("yagni-none-found"));
    }
}
