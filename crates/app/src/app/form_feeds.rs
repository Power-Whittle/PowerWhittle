//! A toolpath form's feeds and speeds: worked out for the material under the vectors picked
//! as the form opens and as that changes, the line under the bit saying what they are for,
//! Pick Material… where no material is known, and the cut-result buttons that tune them.
//!
//! A toolpath being edited keeps the feeds it was made with until Use These Feeds is
//! pressed, so opening one never changes how it cuts.

use super::{CutCraftApp, HoverHint, Tool, Value, egui, passes, tr};
use powerwhittle_core::document::EntityId;
use powerwhittle_core::feeds_source::{FeedsFrom, FeedsSource};
use powerwhittle_core::feeds_speeds::{CutResult, Pick};
use powerwhittle_core::material_library::MaterialLibrary;
use powerwhittle_core::toolpath_feeds::{Feeds, unsure};
use std::collections::BTreeMap;

/// Where a toolpath form keeps the bits it cuts with: its own, its clearing bits, and 3D
/// Finishing's list. Bits that cut before it are only asked for their shape.
const SLOTS: [&str; 3] = ["tool", "clearance_tools", "tools"];

/// A bit's feed, plunge, spindle speed and depth per pass.
type Four = [f64; 4];

/// What the open form's bits were last given, by name: one still cutting with it follows
/// the material as it changes.
#[derive(Default)]
pub(super) struct Filled(BTreeMap<String, Four>);

fn four(tool: &Tool) -> Four {
    [
        tool.feed_rate,
        tool.plunge_rate,
        tool.spindle_speed,
        tool.pass_depth,
    ]
}

fn same(a: Four, b: Four) -> bool {
    a.iter().zip(b).all(|(a, b)| (a - b).abs() < 1e-6)
}

/// What the Bit block says of the form's feeds, and the buttons it offers.
pub(super) struct Shown {
    pub(super) line: String,
    /// The material is not known: the line is a warning.
    pub(super) unsure: bool,
    pub(super) offers_material: bool,
    /// The form's bit has other feeds than it would be given now: what those are.
    pub(super) now: Option<String>,
    pub(super) results: Option<Results>,
}

/// The cut-result buttons' state, for one material.
pub(super) struct Results {
    pub(super) material: String,
    pub(super) ready: Ready,
    pub(super) proven: bool,
    pub(super) can_undo: bool,
    /// How far results have moved the chip load, percent.
    pub(super) moved: f64,
}

/// Whether a cut result can be given.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Ready {
    /// The toolpath calculated cuts with the feeds worked out now: a result is about them.
    Yes,
    NotCutYet,
    /// A window holding a copy of the Bit Library is open.
    Blocked,
}

/// What was pressed in it.
#[derive(Clone, Debug, PartialEq)]
pub(super) enum Ask {
    UseThese,
    Material(String),
    Result(CutResult),
    Undo,
}

impl CutCraftApp {
    /// Everything feeds are worked out from.
    pub(super) fn feeds(&self) -> Feeds<'_> {
        Feeds {
            tools: &self.tools,
            library: &self.materials,
            spindle: self.spindle_limits(),
        }
    }

    /// The open form's id where it is a toolpath's, for its feeds; empty for any other.
    pub(super) fn cutting_form(&self) -> &'static str {
        (self.form.as_ref())
            .filter(|f| f.kind.is_toolpath())
            .map_or("", |f| f.id)
    }

    /// The vectors the open form cuts: the toolpath's being edited, else the ones picked
    /// (none picked after Calculate: the ones it was made from).
    fn form_vectors(&self) -> Vec<EntityId> {
        let of = |id: &EntityId| self.doc.toolpaths.get(id).map(|t| t.vectors.clone());
        let form = self.form.as_ref();
        if let Some(edited) = form.and_then(|f| f.editing.as_ref()).and_then(of) {
            return edited;
        }
        if self.doc.selection.is_empty()
            && let Some(made) = form.and_then(|f| f.made.as_ref()?.ids.first())
            && let Some(vectors) = of(made)
        {
            return vectors;
        }
        self.doc.selection.iter().copied().collect()
    }

    /// The materials the open form cuts; `None` when the job names none at all.
    pub(super) fn form_material(&self) -> Option<Pick> {
        self.doc.cutting_pick(self.form_vectors())
    }

    /// `current`, a bit of the open form, with the feeds it would be given for `pick` at the
    /// stepover it has. `None` where feeds do not go by the material (a laser, a drill, a
    /// drag knife) or the bit is not the Bit Library's.
    fn fed_for(&self, current: &Tool, pick: Option<&Pick>) -> Option<Tool> {
        let form = self.cutting_form();
        if form.is_empty() || form == powerwhittle_core::drag_knife::STRATEGY {
            return None;
        }
        let listed = self.tools.get(&current.name)?;
        if !(current.shape_differences(listed, self.doc.job.units)).is_empty() {
            return None;
        }
        let feeds = self.feeds();
        if feeds.source(&current.name, pick)?.from == FeedsFrom::NotByMaterial {
            return None;
        }
        let auto = self.auto_cut(current);
        let stepover = auto.map_or(current.stepover, |(step, _)| step);
        let picked = feeds.pick(&current.name, form, pick, Some(stepover))?;
        let mut tool = Tool {
            feed_rate: picked.feed_rate,
            plunge_rate: picked.plunge_rate,
            spindle_speed: picked.spindle_speed,
            pass_depth: picked.pass_depth,
            step: 0.0,
            step_even: false,
            ..current.clone()
        };
        passes::keep_step(current, &mut tool);
        if let Some((_, pass_depth)) = auto {
            // Auto's own pass depth, the one it cuts at
            tool.pass_depth = pass_depth;
        }
        Some(tool)
    }

    /// For the bit `tool` in an Auto pocket's form: the stepover its feeds go by (its thin
    /// bite) and the pass depth Auto cuts at. `None` for any other form, or a Manual pocket.
    fn auto_cut(&self, tool: &Tool) -> Option<(f64, f64)> {
        if self.cutting_form() != "pocket_toolpath" {
            return None;
        }
        let params = &self.form.as_ref()?.params;
        let mut p: cmd_pocket_toolpath::Params = serde_json::from_value(params.clone()).ok()?;
        p.tool = tool.clone();
        cmd_pocket_toolpath::auto_cut(&p, &self.doc.job.clearing)
    }

    /// Gives the open form's bits the feeds for the material it cuts: every one of them when
    /// `all`, else only those still cutting with the feeds they were last given. Whether any
    /// changed.
    fn feed_form_bits(&mut self, all: bool) -> bool {
        if self.cutting_form().is_empty() {
            return false;
        }
        let Some(form) = self.form.as_ref() else {
            return false;
        };
        if !all && form.feeds.0.is_empty() {
            return false;
        }
        let pick = self.form_material();
        let mut fed: Vec<(String, Tool)> = vec![];
        for slot in SLOTS {
            let bits = match form.params.get(slot) {
                Some(Value::Array(list)) => (list.iter().enumerate())
                    .map(|(i, bit)| (format!("/{slot}/{i}"), bit))
                    .collect(),
                Some(bit) if bit.is_object() => vec![(format!("/{slot}"), bit)],
                _ => vec![],
            };
            for (at, bit) in bits {
                let Ok(now) = serde_json::from_value::<Tool>(bit.clone()) else {
                    continue;
                };
                let follows =
                    (form.feeds.0.get(&now.name)).is_some_and(|last| same(*last, four(&now)));
                if (all || follows)
                    && let Some(tool) = self.fed_for(&now, pick.as_ref())
                {
                    fed.push((at, tool));
                }
            }
        }
        let Some(form) = self.form.as_mut() else {
            return false;
        };
        let mut changed = false;
        for (at, tool) in fed {
            form.feeds.0.insert(tool.name.clone(), four(&tool));
            if let Some(slot) = form.params.pointer_mut(&at) {
                let tool = serde_json::to_value(tool).expect("tools serialize");
                if *slot != tool {
                    *slot = tool;
                    changed = true;
                }
            }
        }
        changed
    }

    /// The open form's bits given the feeds for its material, whatever they had: a new form,
    /// one reset or loaded, and Use These Feeds.
    pub(super) fn fill_form_feeds(&mut self) {
        self.feed_form_bits(true);
    }

    /// Once a frame while a form shows: bits still cutting with the feeds they were given
    /// follow the vectors picked, their material, and the stepover as they change.
    pub(super) fn follow_form_feeds(&mut self) {
        if self.feed_form_bits(false)
            && let Some(form) = &mut self.form
        {
            form.dirty = true;
        }
    }

    /// `tool` was just picked for the open form, with the feeds for its material.
    pub(super) fn note_fed(&mut self, tool: &Tool) {
        if let Some(form) = &mut self.form {
            form.feeds.0.insert(tool.name.clone(), four(tool));
        }
    }

    /// The bit the line is about: the form's own, else the first of its list.
    fn form_bit(&self) -> Option<Tool> {
        let params = &self.form.as_ref()?.params;
        let bit = params
            .get("tool")
            .filter(|t| t.is_object())
            .or_else(|| params.get("tools")?.get(0))?;
        serde_json::from_value(bit.clone()).ok()
    }

    /// What the Bit block says of the open form's feeds; `None` for a form that does not cut
    /// by material.
    pub(super) fn form_feeds(&self) -> Option<Shown> {
        let bit = self.form_bit()?;
        let pick = self.form_material();
        let fed = self.fed_for(&bit, pick.as_ref())?;
        let source = self.feeds().source(&bit.name, pick.as_ref())?;
        let units = self.doc.job.units;
        let exact = match &source.from {
            FeedsFrom::Material(name) => Some(name.clone()),
            _ => None,
        };
        Some(Shown {
            line: self.source_words(&source),
            unsure: source.unsure(),
            offers_material: source.unsure()
                || source.active
                || matches!(source.from, FeedsFrom::Category { .. }),
            now: (!same(four(&bit), four(&fed))).then(|| {
                tr!(
                    "form-feeds-now",
                    feed = units.feed(fed.feed_rate, 0),
                    speed = format!("{:.0}", fed.spindle_speed),
                    depth = units.length(fed.pass_depth, 2)
                )
            }),
            results: exact.and_then(|material| self.results(&bit, &fed, material)),
        })
    }

    /// Where the feeds come from, naming the layers without a material beside others that
    /// have one.
    fn source_words(&self, source: &FeedsSource) -> String {
        let layers = unsure(&self.doc, &self.form_vectors(), source)
            .filter(|u| u.material.is_none())
            .map_or_else(Vec::new, |u| u.layers);
        if layers.is_empty() {
            powerwhittle_tool_database::feeds_page::source_line(source)
        } else {
            tr!(
                "form-feeds-layers",
                count = layers.len(),
                layers = layers.join(", ")
            )
        }
    }

    /// The cut-result buttons for `bit` cutting `material`, once its toolpath is calculated.
    fn results(&self, bit: &Tool, fed: &Tool, material: String) -> Option<Results> {
        let made = self.form.as_ref()?.made.as_ref()?;
        let cut = (made.ids.iter())
            .filter_map(|id| self.doc.toolpaths.get(id))
            .find(|t| t.tool.name == bit.name)?;
        let kept = (self.tools.get(&bit.name)?.nudges.iter())
            .find(|n| n.material.eq_ignore_ascii_case(&material));
        let cut_with_these = !cut.stale
            && same(four(&cut.tool), four(fed))
            && same(four(bit), four(fed))
            && (cut.tool.stepover - self.auto_cut(bit).map_or(bit.stepover, |(step, _)| step))
                .abs()
                < 1e-6;
        let ready = if self.feeds_page_blocked() {
            Ready::Blocked
        } else if cut_with_these {
            Ready::Yes
        } else {
            Ready::NotCutYet
        };
        Some(Results {
            ready,
            proven: kept.is_some_and(|n| n.proven),
            can_undo: kept.is_some_and(|n| !n.history.is_empty()),
            moved: kept.map_or(0.0, |n| (n.factor - 1.0) * 100.0),
            material,
        })
    }

    /// Does what was pressed under the form's bit.
    pub(super) fn feeds_asked(&mut self, ask: Ask) {
        match ask {
            Ask::UseThese => {
                self.fill_form_feeds();
                if let Some(form) = &mut self.form {
                    form.dirty = true;
                }
                self.status.set_message(&tr!("form-feeds-used"));
            }
            Ask::Material(name) => self.name_form_material(&name),
            Ask::Result(result) => self.cut_result(Some(result)),
            Ask::Undo => self.cut_result(None),
        }
    }

    /// Pick Material…: the job (or each layer) that names no known material under the open
    /// form now names `material`, and the form's bits take the feeds for it.
    fn name_form_material(&mut self, material: &str) {
        let job = self.doc.job_material().to_owned();
        let replaced: Vec<String> = match self.form_material() {
            Some(Pick::Materials(names)) => (names.into_iter())
                .filter(|n| self.materials.get(n).is_none())
                .collect(),
            _ => vec![String::new()],
        };
        let mut steps: Vec<(&str, Value)> = vec![];
        if replaced.iter().any(|n| n.eq_ignore_ascii_case(&job))
            && let Some(command) = self.registry.get("job_setup")
        {
            let mut params = command.initial_params(&self.doc);
            params["material"] = Value::from(material);
            steps.push(("job_setup", params));
        }
        let vectors = self.form_vectors();
        for name in replaced.iter().filter(|n| !n.is_empty()) {
            for layer in self.doc.layers_cut_from(vectors.iter().copied(), name) {
                let mut params = cmd_layer_properties::Params::from(layer.clone());
                material.clone_into(&mut params.material);
                let params = serde_json::to_value(params).expect("layer settings serialise");
                steps.push(("layer_properties", params));
            }
        }
        // the job's, not the form's: its Cancel keeps the material named
        if let Some(form) = &mut self.form {
            form.in_list = true;
        }
        let failed = (steps.iter()).find_map(|(id, params)| self.apply(id, params).err());
        if let Some(form) = &mut self.form {
            form.in_list = false;
            form.dirty = true;
        }
        self.fill_form_feeds();
        self.status.set_message(
            &failed.unwrap_or_else(|| tr!("form-feeds-material-set", material = material)),
        );
    }

    /// A cut result for the open form's bit and material kept with the bit in the Bit
    /// Library (`None`: the last one taken back), and the form's bit given its new feeds.
    fn cut_result(&mut self, result: Option<CutResult>) {
        let Some(shown) = self.form_feeds().and_then(|s| s.results) else {
            return;
        };
        let Some((name, listed)) = self
            .form_bit()
            .and_then(|b| Some((b.name.clone(), self.tools.get(&b.name)?.clone())))
        else {
            return;
        };
        if shown.ready == Ready::Blocked || (result.is_some() && shown.ready != Ready::Yes) {
            return;
        }
        let mut bit = listed;
        let nudge = bit.nudge_mut(&shown.material);
        match result {
            Some(result) => {
                let at = std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .map_or(0, |d| d.as_secs());
                nudge.report(result, at);
            }
            None => {
                nudge.undo();
            }
        }
        bit.nudges
            .retain(|n| !n.history.is_empty() || (n.factor - 1.0).abs() > 1e-9);
        let before = self.fed_now();
        let kept = self.tools.clone();
        self.tools.put(bit);
        let after = self.fed_now();
        let unmoved = matches!((before, after), (Some(a), Some(b)) if same(a, b));
        if unmoved && matches!(result, Some(r) if r != CutResult::Clean) {
            // a limit holds the feed where it is: keeping the result would change nothing now
            // and surprise later
            self.tools = kept;
            self.status.set_message(&tr!(
                if result == Some(CutResult::BurnOrDust) {
                    "form-feeds-held-fast"
                } else {
                    "form-feeds-held-slow"
                },
                bit = name
            ));
            return;
        }
        self.fill_form_feeds();
        if let Some(form) = &mut self.form {
            form.dirty = true;
        }
        let done = match result {
            Some(CutResult::Clean) => {
                tr!("form-feeds-proven", bit = name, material = shown.material)
            }
            Some(CutResult::BurnOrDust) => tr!("form-feeds-faster", material = shown.material),
            Some(CutResult::ChatterOrBogging) => {
                tr!("form-feeds-slower", material = shown.material)
            }
            None => tr!("form-feeds-undone", material = shown.material),
        };
        self.tools_changed(&done);
    }

    /// The feeds the form's bit would be given now.
    fn fed_now(&self) -> Option<Four> {
        let pick = self.form_material();
        let fed = self.fed_for(&self.form_bit()?, pick.as_ref())?;
        Some(four(&fed))
    }
}

/// The Bit block's lines on the form's feeds; what was pressed.
pub(super) fn show(ui: &mut egui::Ui, shown: &Shown, materials: &MaterialLibrary) -> Option<Ask> {
    let mut ask = None;
    ui.horizontal_wrapped(|ui| {
        if shown.unsure {
            ui.colored_label(ui.visuals().warn_fg_color, &shown.line);
        } else {
            ui.weak(&shown.line);
        }
        if shown.offers_material {
            ask = material_menu(ui, materials).map(Ask::Material);
        }
    });
    if let Some(now) = &shown.now {
        ui.horizontal_wrapped(|ui| {
            ui.colored_label(ui.visuals().warn_fg_color, now);
            if ui
                .button(tr!("form-feeds-use"))
                .on_hover_hint(tr!("form-feeds-use.tooltip"))
                .clicked()
            {
                ask = Some(Ask::UseThese);
            }
        });
    }
    if let Some(results) = &shown.results {
        ask = result_buttons(ui, results).or(ask);
    }
    ask
}

/// Pick Material…: the Materials Library's materials by class; the one picked.
fn material_menu(ui: &mut egui::Ui, materials: &MaterialLibrary) -> Option<String> {
    let mut picked = None;
    let button = egui::ComboBox::from_id_salt("form-feeds-material")
        .selected_text(tr!("form-feeds-pick"))
        .show_ui(ui, |ui| {
            let mut name = String::new();
            crate::form::material_choices(ui, &mut name, materials);
            picked = Some(name).filter(|n| !n.is_empty());
        })
        .response;
    crate::marks::note(ui, "button:Pick Material…", button.rect);
    button.on_hover_hint(tr!("form-feeds-pick.tooltip"));
    picked
}

/// How did it cut?, with a button for each answer and Undo.
fn result_buttons(ui: &mut egui::Ui, results: &Results) -> Option<Ask> {
    let mut ask = None;
    let why_not = if results.ready == Ready::Blocked {
        tr!("form-feeds-blocked")
    } else {
        tr!("form-feeds-not-cut-yet")
    };
    let heading = tr!("form-feeds-how", material = results.material.clone());
    ui.label(&heading)
        .on_hover_hint(tr!("form-feeds-how.tooltip"));
    ui.horizontal_wrapped(|ui| {
        let usable = results.ready == Ready::Yes;
        for (result, key, enabled) in [
            (CutResult::BurnOrDust, "form-feeds-burn", usable),
            (CutResult::ChatterOrBogging, "form-feeds-chatter", usable),
            (
                CutResult::Clean,
                "form-feeds-clean",
                usable && !results.proven,
            ),
        ] {
            let button = ui.add_enabled(enabled, egui::Button::new(tr!(key)));
            let button = if enabled || usable {
                button.on_hover_hint(tr!(&format!("{key}.tooltip")))
            } else {
                button.on_disabled_hover_text(&why_not)
            };
            if button.clicked() {
                ask = Some(Ask::Result(result));
            }
        }
        if results.can_undo
            && ui
                .add_enabled(
                    results.ready != Ready::Blocked,
                    egui::Button::new(tr!("form-feeds-undo")),
                )
                .on_hover_hint(tr!("form-feeds-undo.tooltip"))
                .clicked()
        {
            ask = Some(Ask::Undo);
        }
    });
    if results.proven {
        ui.weak(tr!("form-feeds-is-proven"));
    } else if results.moved.abs() >= 0.5 {
        let moved = format!("{:+.0}", results.moved);
        ui.weak(tr!("form-feeds-moved", moved = moved));
    }
    if results.ready == Ready::NotCutYet {
        ui.weak(&why_not);
    }
    ask
}
