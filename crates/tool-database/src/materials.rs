//! The Materials Library window, laid out as the Bit Library: the classes, each over its
//! materials softest first, on the left; the picked material's settings (hardness, surface
//! speed, chip factor, cutting energy) or the class's defaults on the right, with the bits
//! that keep feeds and speeds of their own for the material. Add Tool picks a bit with the
//! tool selector and gives it feeds of its own for the material, as worked out for it now.
//! Edits are made to copies; only Apply and OK hand them back.

use crate::manager::{length, percent, rate};
use eframe::egui;
use powerwhittle_bug_report::hint::HoverHint;
use powerwhittle_bug_report::number::Number;
use powerwhittle_core::document::Units;
use powerwhittle_core::material_class::MaterialClass;
use powerwhittle_core::material_library::{Material, MaterialLibrary};
use powerwhittle_core::toolpath::{CuttingData, RateUnits, Tool, ToolDatabase};

/// What is picked in the tree.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum MaterialPick {
    Class(MaterialClass),
    /// A material, by its index in the library.
    Material(usize),
}

/// What the window asks of the app.
#[derive(Debug, PartialEq)]
pub enum MaterialsOutcome {
    /// Keep the edited library and tools; leave the window open.
    Apply,
    /// Keep them and close the window.
    Ok,
    /// Close, dropping the edits.
    Cancel,
    /// Open the tool selector on [`MaterialsWindow::tools`]; the bit picked goes to
    /// [`MaterialsWindow::add_tool`].
    AddTool,
}

/// The open window.
pub struct MaterialsWindow {
    pub library: MaterialLibrary,
    /// The tools, whose feeds and speeds for the materials are edited here too.
    pub tools: ToolDatabase,
    pub pick: Option<MaterialPick>,
    /// The tools as the window opened on them: what it changed is told from them, so its
    /// OK keeps edits made in the Bit Library meanwhile.
    opened_on: ToolDatabase,
    /// The library as last kept (opened, or Apply): it differs while changes wait.
    saved_library: MaterialLibrary,
    /// Closed with changes not applied: it asks Apply or Discard first.
    closing: bool,
    /// The active machine's limits, which feeds worked out for a material stay inside.
    pub spindle: powerwhittle_core::feeds_speeds::SpindleLimits,
}

/// The window's share of the screen when it first opens.
const WINDOW_SHARE: f32 = 0.6;

impl MaterialsWindow {
    pub fn new(library: &MaterialLibrary, tools: &ToolDatabase) -> Self {
        Self {
            library: library.clone(),
            tools: tools.clone(),
            pick: None,
            opened_on: tools.clone(),
            saved_library: library.clone(),
            closing: false,
            spindle: powerwhittle_core::feeds_speeds::SpindleLimits::default(),
        }
    }

    /// `now`, the bit library as it is (the Bit Library may have changed it while this
    /// window was open), with this window's own edits made to it: each bit's feeds for the
    /// materials and classes, and the Material list. Tools added, deleted or edited
    /// elsewhere meanwhile stay as they are.
    #[must_use]
    pub fn tools_onto(&self, now: &ToolDatabase) -> ToolDatabase {
        // the same tool here: by its name, and a catalogue's entry only by a catalogue's
        // (a copy in My Bits shares its name)
        fn find<'a>(db: &'a ToolDatabase, name: &str, catalogue: bool) -> Option<&'a Tool> {
            db.tools
                .iter()
                .find(|t| t.name == name && db.is_catalogue(t) == catalogue)
        }
        let mut out = now.clone();
        for tool in &mut out.tools {
            let catalogue = now.is_catalogue(tool);
            // or by the name it had, when renamed meanwhile
            let name = if find(&self.opened_on, &tool.name, catalogue).is_some() {
                tool.name.as_str()
            } else {
                now.renamed
                    .iter()
                    .find(|(old, new)| {
                        **new == tool.name && find(&self.opened_on, old, catalogue).is_some()
                    })
                    .map_or(tool.name.as_str(), |(old, _)| old.as_str())
            };
            let (Some(mine), Some(before)) = (
                find(&self.tools, name, catalogue),
                find(&self.opened_on, name, catalogue),
            ) else {
                continue;
            };
            if mine.materials != before.materials {
                tool.materials.clone_from(&mine.materials);
            }
        }
        let had = |list: &[String], m: &str| list.iter().any(|n| n.eq_ignore_ascii_case(m));
        out.materials
            .retain(|m| had(&self.tools.materials, m) || !had(&self.opened_on.materials, m));
        for m in &self.tools.materials {
            if !had(&self.opened_on.materials, m) && !had(&out.materials, m) {
                out.materials.push(m.clone());
            }
        }
        if self.tools.material != self.opened_on.material {
            out.material.clone_from(&self.tools.material);
        }
        out
    }

    /// After Apply: the window goes on from `tools`, the database as saved.
    pub fn applied(&mut self, tools: &ToolDatabase) {
        self.tools = tools.clone();
        self.opened_on = tools.clone();
        self.saved_library = self.library.clone();
        self.closing = false;
    }

    /// There are edits Apply or OK hasn't kept yet.
    pub fn dirty(&self) -> bool {
        self.library != self.saved_library || self.tools != self.opened_on
    }

    /// The Bit Library kept edits (the Add Bit picker's Select, say): the window goes
    /// on from `now`, its own edits still unkept on top, so Cancel still drops only those.
    pub fn rebase(&mut self, now: &ToolDatabase) {
        self.tools = self.tools_onto(now);
        self.opened_on = now.clone();
    }

    /// The picked material's name, when one is picked.
    fn material(&self) -> Option<&Material> {
        match self.pick {
            Some(MaterialPick::Material(i)) => self.library.materials.get(i),
            _ => None,
        }
    }

    /// The bit `name` (picked with the tool selector) gets feeds and speeds of its own for
    /// the picked material: as they are worked out for it now, to change by hand. Nothing for
    /// a class: a class's materials are each worked out.
    pub fn add_tool(&mut self, name: &str) {
        let Some(i) = self.tools.index_of(name) else {
            return;
        };
        let Some(MaterialPick::Material(m)) = self.pick else {
            return;
        };
        let Some(material) = self.library.materials.get(m).map(|m| m.name.clone()) else {
            return;
        };
        let tool = &self.tools.tools[i];
        let pick = powerwhittle_core::feeds_speeds::Pick::Materials(vec![material.clone()]);
        let data = CuttingData {
            material: material.clone(),
            ..tool
                .for_pick(&pick, &self.library, self.spindle)
                .cutting("")
        };
        let tool = &mut self.tools.tools[i];
        if !tool
            .materials
            .iter()
            .any(|d| d.material.eq_ignore_ascii_case(&material))
        {
            tool.materials.push(data);
        }
        self.tools.add_material(&material);
    }

    /// A new material in the picked class (Wood when none is), picked: with only a name,
    /// it takes everything else from its class.
    pub fn new_material(&mut self) {
        let class = match self.pick {
            Some(MaterialPick::Class(c)) => c,
            Some(MaterialPick::Material(i)) => self.library.materials[i].class,
            None => MaterialClass::Wood,
        };
        let mut name = "New Material".to_owned();
        let mut n = 2;
        while self.library.get(&name).is_some() {
            name = format!("New Material {n}");
            n += 1;
        }
        self.library.materials.push(Material::custom(&name, class));
        self.pick = Some(MaterialPick::Material(self.library.materials.len() - 1));
    }

    /// Deletes the picked material, with every bit's feeds kept for it.
    pub fn delete_material(&mut self) {
        let Some(MaterialPick::Material(i)) = self.pick else {
            return;
        };
        let gone = self.library.materials.remove(i).name;
        for tool in &mut self.tools.tools {
            tool.materials
                .retain(|d| !d.material.eq_ignore_ascii_case(&gone));
        }
        self.pick = None;
    }

    /// Renames material `i`, its feeds on every bit following.
    fn rename(&mut self, i: usize, from: &str) {
        let to = self.library.materials[i].name.clone();
        for tool in &mut self.tools.tools {
            for d in &mut tool.materials {
                if d.material.eq_ignore_ascii_case(from) {
                    d.material.clone_from(&to);
                }
            }
        }
        for m in &mut self.tools.materials {
            if m.eq_ignore_ascii_case(from) {
                m.clone_from(&to);
            }
        }
        if self.tools.material.eq_ignore_ascii_case(from) {
            self.tools.material = to;
        }
    }

    /// Draws the window, in the job's `units` (each bit's own feeds stay in the bit's); what it
    /// asks of the app, if anything.
    pub fn show(&mut self, ctx: &egui::Context, units: Units) -> Option<MaterialsOutcome> {
        use powerwhittle_bug_report::unapplied::{self, Answer};
        let mut open = true;
        let mut outcome = None;
        let dirty = self.dirty();
        let size = ctx.content_rect().size() * WINDOW_SHARE;
        powerwhittle_bug_report::dialog_with_panels(
            ctx,
            egui::Id::unique("materials_library_window"),
            &powerwhittle_i18n::t!("Materials Library"),
            size,
            &mut open,
            |ui| {
                powerwhittle_bug_report::mark(ui, "Materials Library window");
                unapplied::hold_close(ui, dirty);
                if self.closing {
                    match unapplied::question(ui.ctx(), "materials_apply_question") {
                        Some(Answer::ApplyAndClose) => outcome = Some(MaterialsOutcome::Ok),
                        Some(Answer::Discard) => outcome = Some(MaterialsOutcome::Cancel),
                        Some(Answer::KeepEditing) => self.closing = false,
                        None => {}
                    }
                }
                egui::Panel::bottom("materials_buttons").show(ui, |ui| {
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.button(powerwhittle_i18n::t!("Cancel")).clicked() {
                            outcome = Some(MaterialsOutcome::Cancel);
                        }
                        if ui.button(powerwhittle_i18n::t!("OK")).clicked() {
                            outcome = Some(MaterialsOutcome::Ok);
                        }
                        if unapplied::apply_button(ui, dirty) {
                            outcome = Some(MaterialsOutcome::Apply);
                        }
                        ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                            unapplied::note(ui, dirty);
                        });
                    });
                });
                egui::Panel::left("materials_tree")
                    .resizable(true)
                    .default_size(size.x * 0.35)
                    .show(ui, |ui| {
                        egui::Panel::bottom("materials_tree_buttons").show(ui, |ui| {
                            ui.horizontal(|ui| {
                                if ui.button(powerwhittle_i18n::t!("New Material")).clicked() {
                                    self.new_material();
                                }
                                let picked = self.material().is_some();
                                if ui
                                    .add_enabled(
                                        picked,
                                        egui::Button::new(powerwhittle_i18n::t!("Delete")),
                                    )
                                    .on_hover_hint(powerwhittle_i18n::t!(
                                        "Deletes the material and every bit's feeds for it"
                                    ))
                                    .clicked()
                                {
                                    self.delete_material();
                                }
                            });
                        });
                        egui::ScrollArea::both().show(ui, |ui| self.tree(ui, units));
                    });
                egui::CentralPanel::default().show(ui, |ui| {
                    egui::ScrollArea::vertical().show(ui, |ui| {
                        if self.details(ui, units) {
                            outcome = Some(MaterialsOutcome::AddTool);
                        }
                    });
                });
            },
        );
        // the close box drops the edits only once asked, while some wait
        if !open {
            if dirty {
                self.closing = true;
            } else {
                outcome = Some(MaterialsOutcome::Cancel);
            }
        }
        outcome
    }

    fn tree(&mut self, ui: &mut egui::Ui, units: Units) {
        for class in MaterialClass::ALL {
            let id = ui.make_persistent_id(("material_class", class.number()));
            egui::collapsing_header::CollapsingState::load_with_default_open(ui.ctx(), id, true)
                .show_header(ui, |ui| {
                    let text = format!("{}. {}", class.number(), class.name());
                    let picked = self.pick == Some(MaterialPick::Class(class));
                    let label = ui.selectable_label(picked, egui::RichText::new(text).strong());
                    if label.on_hover_hint(class.scale(units)).clicked() {
                        self.pick = Some(MaterialPick::Class(class));
                    }
                })
                .body(|ui| {
                    let mut order: Vec<usize> = (0..self.library.materials.len())
                        .filter(|&i| self.library.materials[i].class == class)
                        .collect();
                    order.sort_by(|&a, &b| {
                        let m = &self.library.materials;
                        m[a].hardness.total_cmp(&m[b].hardness)
                    });
                    for i in order {
                        let m = &self.library.materials[i];
                        ui.horizontal(|ui| {
                            let picked = self.pick == Some(MaterialPick::Material(i));
                            if ui.selectable_label(picked, &m.name).clicked() {
                                self.pick = Some(MaterialPick::Material(i));
                            }
                            if m.hardness > 0.0 {
                                ui.weak(m.class.hardness_shown(m.hardness, units));
                            }
                        });
                    }
                });
        }
    }

    /// The picked material's or class's settings and bits; whether Add Tool was clicked.
    fn details(&mut self, ui: &mut egui::Ui, units: Units) -> bool {
        match self.pick {
            Some(MaterialPick::Material(i)) if i < self.library.materials.len() => {
                self.material_details(ui, i, units)
            }
            Some(MaterialPick::Class(class)) => self.class_details(ui, class, units),
            _ => {
                ui.weak(powerwhittle_i18n::t!(
                    "Pick a class or material in the list"
                ));
                false
            }
        }
    }

    fn material_details(&mut self, ui: &mut egui::Ui, i: usize, units: Units) -> bool {
        let before = self.library.materials[i].name.clone();
        // what it cuts as now, its class's defaults filling what it does not give
        let cut = self.library.cut(&before);
        let m = &mut self.library.materials[i];
        egui::Grid::new("material_details")
            .num_columns(2)
            .show(ui, |ui| {
                ui.label(powerwhittle_i18n::t!("Name"));
                ui.text_edit_singleline(&mut m.name);
                ui.end_row();
                ui.label(powerwhittle_i18n::t!("Class"));
                egui::ComboBox::from_id_salt("material_class")
                    .selected_text(format!("{}. {}", m.class.number(), m.class.name()))
                    .show_ui(ui, |ui| {
                        for c in MaterialClass::ALL {
                            let text = format!("{}. {}", c.number(), c.name());
                            ui.selectable_value(&mut m.class, c, text);
                        }
                    });
                ui.end_row();
                ui.label(powerwhittle_i18n::t!("Hardness"))
                    .on_hover_hint(powerwhittle_i18n::t!(
                        "Where it sits in its class, and how its class's surface speed and \
                         cutting energy are placed for it when it has none of its own. 0 \
                         is not known: it is taken as halfway through its class"
                    ));
                ui.horizontal(|ui| {
                    crate::material_fields::hardness_field(ui, m, units, "Hardness");
                    ui.weak(m.class.scale(units));
                });
                ui.end_row();
                crate::material_fields::cutting_fields(ui, m, cut.as_ref(), units);
                ui.label(powerwhittle_i18n::t!("Notes"));
                ui.text_edit_multiline(&mut m.notes);
                ui.end_row();
            });
        let name = m.name.clone();
        if name != before && !name.trim().is_empty() {
            self.rename(i, &before);
        }
        ui.separator();
        ui.strong(powerwhittle_i18n::t!(
            "Bits with feeds and speeds of their own for it"
        ))
        .on_hover_hint(powerwhittle_i18n::t!(
            "Feeds typed for this material in a bit: they win over the feeds worked out \
                 for it. Every other bit's are worked out from its chip load"
        ));
        let mut remove = None;
        for (t, tool) in self.tools.tools.iter_mut().enumerate() {
            let Some(at) = tool
                .materials
                .iter()
                .position(|d| d.material.eq_ignore_ascii_case(&name))
            else {
                continue;
            };
            let mut data = tool.materials[at].clone();
            ui.push_id(("material_tool", t), |ui| {
                ui.horizontal(|ui| {
                    ui.label(&tool.name);
                    if ui
                        .small_button("×")
                        .on_hover_hint(powerwhittle_i18n::t!("Remove its feeds for this material"))
                        .clicked()
                    {
                        remove = Some((t, at));
                    }
                });
                if data_row(ui, &mut data, tool.units, tool.rate_units) {
                    tool.materials[at] = data;
                }
            });
        }
        if let Some((t, at)) = remove {
            self.tools.tools[t].materials.remove(at);
        }
        ui.button(powerwhittle_i18n::t!("Add Tool…"))
            .on_hover_hint(powerwhittle_i18n::t!(
                "Pick a bit with the bit selector: it gets feeds and speeds of its own for \
                 this material, as worked out for it now, to change by hand"
            ))
            .clicked()
    }

    /// The class's span and its defaults; never asks for Add Tool (a class's materials are
    /// each worked out).
    fn class_details(&mut self, ui: &mut egui::Ui, class: MaterialClass, units: Units) -> bool {
        ui.heading(format!("{}. {}", class.number(), class.name()));
        let members: Vec<&Material> = self
            .library
            .in_class(class)
            .into_iter()
            .filter(|m| m.hardness > 0.0)
            .collect();
        if let (Some(soft), Some(hard)) = (members.first(), members.last()) {
            ui.weak(powerwhittle_i18n::tr!(
                "tool-database-class-span",
                soft = soft.name.clone(),
                soft_hardness = class.hardness_shown(soft.hardness, units),
                hard = hard.name.clone(),
                hard_hardness = class.hardness_shown(hard.hardness, units),
                scale = class.scale(units).to_string()
            ));
        }
        ui.separator();
        crate::material_fields::class_defaults(ui, self.library.defaults_mut(class), units);
        false
    }
}

/// One set of cutting data in a row: feed, plunge, spindle, pass depth and stepovers.
/// Whether any changed.
fn data_row(ui: &mut egui::Ui, d: &mut CuttingData, units: Units, rates: RateUnits) -> bool {
    let mut changed = false;
    ui.horizontal_wrapped(|ui| {
        ui.label(powerwhittle_i18n::t!("Feed"));
        changed |= rate(ui, "Feed", &mut d.feed_rate, rates);
        ui.label(powerwhittle_i18n::t!("Plunge"));
        changed |= rate(ui, "Plunge", &mut d.plunge_rate, rates);
        ui.label(powerwhittle_i18n::t!("Spindle"));
        changed |= ui
            .add(
                Number::new(&mut d.spindle_speed)
                    .range(0.0..=f64::MAX)
                    .suffix(" r.p.m.")
                    .name("Spindle"),
            )
            .changed();
        ui.label(powerwhittle_i18n::t!("Pass Depth"));
        changed |= length(ui, "Pass Depth", &mut d.pass_depth, units);
        ui.label(powerwhittle_i18n::t!("Clearing"));
        changed |= percent(ui, "Clearing Stepover", &mut d.stepover);
        ui.label(powerwhittle_i18n::t!("Finishing"));
        changed |= percent(ui, "Finishing Stepover", &mut d.finish_stepover);
    });
    changed
}

#[cfg(test)]
mod tests {
    use super::*;

    fn window() -> MaterialsWindow {
        MaterialsWindow::new(&MaterialLibrary::starter(), &ToolDatabase::starter())
    }

    fn at(w: &MaterialsWindow, name: &str) -> usize {
        w.library
            .materials
            .iter()
            .position(|m| m.name == name)
            .unwrap()
    }

    #[test]
    fn add_tool_gives_the_bit_feeds_of_its_own_for_the_material_not_a_class() {
        let mut w = window();
        let bit = w.tools.tools[0].name.clone();
        w.pick = Some(MaterialPick::Material(at(&w, "Hard Maple")));
        w.add_tool(&bit);
        w.add_tool(&bit);
        let tool = w.tools.get(&bit).unwrap();
        assert_eq!(
            tool.materials
                .iter()
                .filter(|d| d.material == "Hard Maple")
                .count(),
            1,
            "once"
        );
        assert!(w.tools.materials.iter().any(|m| m == "Hard Maple"));
        // as worked out for it now
        let maple = tool
            .materials
            .iter()
            .find(|d| d.material == "Hard Maple")
            .unwrap();
        let pick = powerwhittle_core::feeds_speeds::Pick::Materials(vec!["Hard Maple".into()]);
        let mut fresh = tool.clone();
        fresh.materials.clear();
        let worked = fresh.for_pick(&pick, &w.library, w.spindle);
        assert!((maple.feed_rate - worked.feed_rate).abs() < 1e-9);
        // a class's materials are each worked out: nothing to add
        let before = w.tools.clone();
        w.pick = Some(MaterialPick::Class(MaterialClass::Wood));
        w.add_tool(&bit);
        assert_eq!(w.tools, before);
    }

    #[test]
    fn renaming_or_deleting_a_material_takes_its_feeds_on_every_bit() {
        let mut w = window();
        let bit = w.tools.tools[0].name.clone();
        let i = at(&w, "Cherry");
        w.pick = Some(MaterialPick::Material(i));
        w.add_tool(&bit);
        w.library.materials[i].name = "Black Cherry".into();
        w.rename(i, "Cherry");
        let tool = w.tools.get(&bit).unwrap();
        assert!(tool.materials.iter().any(|d| d.material == "Black Cherry"));
        w.delete_material();
        let tool = w.tools.get(&bit).unwrap();
        assert!(!tool.materials.iter().any(|d| d.material == "Black Cherry"));
        assert!(w.library.get("Black Cherry").is_none());
    }

    #[test]
    fn its_feeds_go_onto_the_tool_database_as_it_is_now_not_as_it_was_when_it_opened() {
        let mut w = window();
        let bit = w.tools.tools[0].name.clone();
        w.pick = Some(MaterialPick::Material(at(&w, "Hard Maple")));
        w.add_tool(&bit);
        // the Bit Library, opened on its own while the library was open: a tool deleted,
        // one added and a bit's own feed changed
        let mut now = ToolDatabase::starter();
        let gone = now.tools.remove(1).name;
        let mut added = now.tools[0].clone();
        added.name = "A New Bit".into();
        now.tools.push(added);
        now.tools[0].feed_rate = 1234.0;
        let merged = w.tools_onto(&now);
        assert!(
            merged.get(&gone).is_none(),
            "the deleted tool stays deleted"
        );
        assert!(merged.get("A New Bit").is_some(), "the added tool stays");
        let tool = merged.get(&bit).unwrap();
        assert_eq!(tool.feed_rate, 1234.0, "the Bit Library's own edit stays");
        assert!(
            tool.materials.iter().any(|d| d.material == "Hard Maple"),
            "the library's feeds are added"
        );
        assert!(merged.materials.iter().any(|m| m == "Hard Maple"));
        // after Apply it goes on from the database as saved
        w.applied(&merged);
        now = merged.clone();
        now.tools[0].materials.clear();
        let again = w.tools_onto(&now);
        assert!(
            again.get(&bit).unwrap().materials.is_empty(),
            "a later Bit Library edit is not undone by the next OK"
        );
    }

    #[test]
    fn a_catalogue_bit_copied_into_my_tools_gets_the_feeds_not_the_catalogue_entry() {
        let mut db = ToolDatabase::starter();
        let mut bit = db.tools[0].clone();
        bit.name = "Maker Bit".into();
        bit.group = "Catalogues/Maker".into();
        db.catalogues.push("Catalogues/Maker".into());
        db.tools.push(bit);
        let mut w = MaterialsWindow::new(&MaterialLibrary::starter(), &db);
        // the Add Bit picker's Copy to My Bits and Select, kept as the Bit Library's
        // Select keeps it
        let mut now = db.clone();
        let catalogue = now.tools.len() - 1;
        crate::tree::copy_to_mine(&mut now, catalogue);
        w.rebase(&now);
        w.pick = Some(MaterialPick::Material(at(&w, "Hard Maple")));
        w.add_tool("Maker Bit");
        let merged = w.tools_onto(&now);
        let has_maple = |t: &powerwhittle_core::toolpath::Tool| {
            t.materials.iter().any(|d| d.material == "Hard Maple")
        };
        let mine = merged.get("Maker Bit").unwrap();
        assert!(!merged.is_catalogue(mine), "the My Bits copy stays");
        assert!(has_maple(mine), "the copy has the feeds");
        assert!(
            !has_maple(&merged.tools[catalogue]),
            "the read-only catalogue entry is left as it was"
        );
    }

    #[test]
    fn its_feeds_follow_a_tool_renamed_in_the_tool_database_meanwhile() {
        let mut w = window();
        let bit = w.tools.tools[0].name.clone();
        w.pick = Some(MaterialPick::Material(at(&w, "Hard Maple")));
        w.add_tool(&bit);
        let mut now = ToolDatabase::starter();
        now.tools[0].name = "Renamed Bit".into();
        now.note_renamed(&bit, "Renamed Bit");
        let merged = w.tools_onto(&now);
        let tool = merged.get("Renamed Bit").unwrap();
        assert!(
            tool.materials.iter().any(|d| d.material == "Hard Maple"),
            "the library's feeds reach the renamed tool"
        );
    }

    #[test]
    fn new_materials_go_in_the_picked_class_with_a_name_of_their_own() {
        let mut w = window();
        w.pick = Some(MaterialPick::Class(MaterialClass::Plastics));
        w.new_material();
        w.pick = Some(MaterialPick::Class(MaterialClass::Plastics));
        w.new_material();
        let Some(MaterialPick::Material(i)) = w.pick else {
            panic!()
        };
        assert_eq!(w.library.materials[i].name, "New Material 2");
        assert_eq!(w.library.materials[i].class, MaterialClass::Plastics);
        assert!(
            w.library.materials[i].custom,
            "a custom material, with only its name"
        );
    }

    #[test]
    fn the_window_draws_each_pick() {
        let ctx = egui::Context::default();
        let mut w = window();
        let bit = w.tools.tools[0].name.clone();
        for pick in [
            None,
            Some(MaterialPick::Class(MaterialClass::Wood)),
            Some(MaterialPick::Material(0)),
        ] {
            w.pick = pick;
            w.add_tool(&bit);
            let input = egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(1200.0, 800.0),
                )),
                ..Default::default()
            };
            ctx.run_pass(input, |ctx| {
                assert_eq!(w.show(ctx, Units::Mm), None);
            })
            .textures_delta
            .clear();
        }
    }
}
