//! Go to, beside what the checks before cutting find: it opens the place where the problem
//! is put right, scrolls to the setting and rings it until it is changed or its form or
//! window closes. It changes nothing in the job itself, but for Recalculate, which makes an
//! out-of-date toolpath again as it is.

use super::{CutCraftApp, EntityId, Value, egui};
use powerwhittle_bug_report::hint::HoverHint;
use powerwhittle_bug_report::{logs, marks};
use powerwhittle_core::preflight::{Finding, Place};
use powerwhittle_i18n::tr;
use powerwhittle_machines::{MachineManager, Setting};

/// How many frames a setting is looked for before it is let be: its form may take a few to
/// turn to its tab and scroll, and one that is not shown is never found.
const SEEK_FRAMES: u8 = 60;

/// What Go to rang last, for the ring to come off once it has done its work.
pub(super) struct WentTo {
    mark: String,
    shown: In,
    /// What it was set to.
    was: Value,
    frames: u8,
}

/// Where the ringed thing is shown.
#[derive(Clone, Copy)]
enum In {
    /// The open form, at its setting keyed `key`.
    Form {
        id: &'static str,
        editing: Option<EntityId>,
        key: &'static str,
    },
    Machine(Setting),
    /// The views, for this toolpath.
    Zones(EntityId),
}

/// What Go to `place` says on its button.
pub(super) fn button(place: Place) -> String {
    match place {
        Place::Recalculate => tr!("check-list-recalculate"),
        Place::Form | Place::Bit | Place::Depth | Place::Entry | Place::Tabs | Place::OntoModel => {
            tr!("check-list-go-to-toolpath")
        }
        Place::KeepOut => tr!("check-list-go-to-zone"),
        Place::MaterialSize => tr!("check-list-go-to-material-size"),
        Place::Clearance => tr!("check-list-go-to-clearance"),
        Place::CylinderDirection => tr!("check-list-go-to-cylinder"),
        Place::Zero => tr!("check-list-go-to-material-setup"),
        Place::MachineBed
        | Place::MachineZ
        | Place::MachineSpindle
        | Place::MachineRotary
        | Place::MachineToolChanger
        | Place::MachineBitChanges
        | Place::MachineFirmware => tr!("check-list-go-to-machine"),
        Place::ToolChanger => tr!("check-list-go-to-tool-changer"),
        Place::BitLibrary => tr!("check-list-go-to-bit-library"),
    }
}

/// What pointing at that button says it does.
pub(super) fn hint(place: Place) -> String {
    match place {
        Place::Recalculate => tr!("check-list-recalculate-hint"),
        Place::Form => tr!("check-list-go-to-form-hint"),
        Place::KeepOut => tr!("check-list-go-to-zone-hint"),
        Place::ToolChanger | Place::BitLibrary => tr!("check-list-go-to-window-hint"),
        _ => tr!("check-list-go-to-setting-hint"),
    }
}

/// The settings `place` may be in a toolpath's form, the first of them the form has is the
/// one; none when nothing is singled out.
pub(super) fn form_keys(place: Place) -> &'static [&'static str] {
    match place {
        Place::Bit => &["tool", "tools"],
        // V-Carve's and the like: the depth its bottom stops at
        Place::Depth => &[
            "flat_depth",
            "depth",
            "cut_depth",
            "flute_depth",
            "slot_depth",
            "pocket_depth",
            "prism_depth",
            "max_cut_depth",
            "max_depth",
            "max_carving_depth",
            // a chamfer's depth comes from how wide it is
            "width",
        ],
        Place::Entry => &["entry", "ramp_plunge_moves"],
        Place::Tabs => &["tabs"],
        Place::OntoModel => &["project_onto_model"],
        _ => &[],
    }
}

/// The setting of Machine Configuration `place` is.
pub(super) fn machine_setting(place: Place) -> Option<Setting> {
    Some(match place {
        Place::MachineBed => Setting::Bed,
        Place::MachineZ => Setting::ZTravel,
        Place::MachineSpindle => Setting::Spindle,
        Place::MachineRotary => Setting::Rotary,
        Place::MachineToolChanger => Setting::ToolChanger,
        Place::MachineBitChanges => Setting::BitChanges,
        Place::MachineFirmware => Setting::Firmware,
        _ => return None,
    })
}

/// What was pressed in the list of checks.
pub(super) enum Asked {
    /// Check Again.
    Again,
    /// Go to this place, where this finding is put right.
    GoTo(Finding, Place),
    /// Go there and fill in the number that puts this finding right.
    Use(Finding),
}

/// Use and the number that puts `finding` right (`number`, where one is known), then a
/// button for each place it is put right, side by side; the one pressed.
pub(super) fn buttons(ui: &mut egui::Ui, finding: &Finding, number: Option<&str>) -> Option<Asked> {
    // nothing to change (a reminder): no empty line under it
    finding.reachable().next()?;
    let mut pressed = None;
    ui.horizontal_wrapped(|ui| {
        if let Some(number) = number
            && (ui.small_button(tr!("check-list-use", value = number)))
                .on_hover_hint(tr!("check-list-use-hint"))
                .clicked()
        {
            pressed = Some(Asked::Use(finding.clone()));
        }
        for place in finding.reachable() {
            if (ui.small_button(button(place)))
                .on_hover_hint(hint(place))
                .clicked()
            {
                pressed = Some(Asked::GoTo(finding.clone(), place));
            }
        }
    });
    pressed
}

impl CutCraftApp {
    /// Go to `place`, where `finding` is put right: opened, with the setting to change rung.
    pub(super) fn go_to(&mut self, ctx: &egui::Context, finding: &Finding, place: Place) {
        logs::step(&format!("Go to {place:?} from {}", finding.check.name()));
        self.stop_ringing(ctx);
        let toolpath = (finding.toolpath).filter(|id| self.doc.toolpaths.contains_key(id));
        if place.of_a_toolpath() {
            // the job changed since: the checks are made again
            let Some(id) = toolpath else { return };
            self.show_toolpaths_tab(ctx);
            self.toolpath_pick.only(Some(id));
            match place {
                Place::Recalculate => {
                    let done = t!("Toolpath recalculated");
                    return self.recalculate_in_background(vec![id], &done, |_| {});
                }
                Place::KeepOut => self.ring_zones(ctx, id),
                _ => self.go_to_toolpath(ctx, id, form_keys(place)),
            }
        } else if let Some(setting) = machine_setting(place) {
            // one open already keeps its edits
            let window =
                (self.machine_window).get_or_insert_with(|| MachineManager::new(&self.machines));
            if let Some(machine) = window.draft.active() {
                let was = setting.of(machine);
                self.ring(ctx, setting.mark().to_owned(), In::Machine(setting), was);
            }
        } else {
            let rotary = self.doc.job.rotary.is_some();
            match place {
                Place::MaterialSize => self.go_to_setup(ctx, "job_setup", &["size"]),
                Place::Clearance => self.go_to_setup(ctx, "job_setup", &["gaps"]),
                Place::CylinderDirection => self.go_to_setup(ctx, "job_setup", &["orientation"]),
                Place::Zero if rotary => {
                    self.go_to_setup(ctx, "material_setup", &["rotary_z_zero"]);
                }
                Place::Zero => self.go_to_setup(ctx, "material_setup", &["z_zero"]),
                Place::ToolChanger => self.tool_changer_window = true,
                // one open already keeps its edits
                Place::BitLibrary if self.tool_manager.is_none() => self.open_tool_database(ctx),
                _ => {}
            }
        }
        // what to do there, still in sight once the checks are not
        self.status
            .set_message(&crate::gui::one_line(&finding.message));
    }

    /// Toolpath `id`'s form, open on the first of `keys` it has; one open on it already is
    /// left as it is, with what has been changed in it.
    fn go_to_toolpath(&mut self, ctx: &egui::Context, id: EntityId, keys: &'static [&'static str]) {
        let open = |app: &Self| app.form.as_ref().is_some_and(|f| f.editing == Some(id));
        if !open(self) {
            self.edit_toolpath();
        }
        // it may be refused (an add-on not agreed to, which says so itself)
        if open(self) {
            self.ring_setting(ctx, keys);
        }
    }

    /// Job Setup or Material Setup (`command`), at the first of `keys` it has.
    fn go_to_setup(
        &mut self,
        ctx: &egui::Context,
        command: &'static str,
        keys: &'static [&'static str],
    ) {
        if self.form.as_ref().is_none_or(|f| f.id != command) {
            self.start_command(command);
        }
        // Set Up Material shows only some of Job Setup
        self.show_all_job_settings();
        if self.form.as_ref().is_some_and(|f| f.id == command) {
            self.ring_setting(ctx, keys);
        }
    }

    /// Rings the first of `keys` the open form has.
    pub(super) fn ring_setting(&mut self, ctx: &egui::Context, keys: &[&'static str]) {
        let Some(form) = &self.form else { return };
        let has = |key: &str| form.fields.iter().any(|f| f.key == key);
        let Some(&key) = keys.iter().find(|key| has(key)) else {
            return;
        };
        let (shown, was) = (
            In::Form {
                id: form.id,
                editing: form.editing,
                key,
            },
            form.params[key].clone(),
        );
        self.ring(ctx, format!("field:{key}"), shown, was);
    }

    /// Lights the keep-out zones toolpath `id` cuts into, in both views.
    fn ring_zones(&mut self, ctx: &egui::Context, id: EntityId) {
        let Some(toolpath) = self.doc.toolpaths.get(&id) else {
            return;
        };
        let radius = toolpath.tool.diameter / 2.0;
        let entered = powerwhittle_core::keep_out::entered(
            self.doc.named_keep_out(),
            &toolpath.moves,
            radius,
        );
        let mut zones: Vec<String> = entered.iter().map(|z| marks::zone(&z.name)).collect();
        if zones.is_empty() {
            // a tiled job's file moves its tile onto the machine's zones: any of them
            zones = (self.doc.named_keep_out().map(|z| marks::zone(&z.name))).collect();
        }
        let Some(first) = zones.first().cloned() else {
            return;
        };
        let was = self.history.revision().into();
        self.ring(ctx, first, In::Zones(id), was);
        marks::spotlight_each(ctx, zones);
        // drawn where they are: nothing to scroll to
        marks::stop_seeking(ctx);
    }

    fn ring(&mut self, ctx: &egui::Context, mark: String, shown: In, was: Value) {
        marks::spotlight(ctx, &mark);
        self.went_to = Some(WentTo {
            mark,
            shown,
            was,
            frames: SEEK_FRAMES,
        });
    }

    /// Takes off the ring Go to put on, if it is still on.
    fn stop_ringing(&mut self, ctx: &egui::Context) {
        if let Some(went) = self.went_to.take()
            && marks::spotlit(ctx, &went.mark)
        {
            marks::clear_spotlight(ctx);
        }
    }

    /// Each frame: the ring Go to put on comes off once its setting is changed, or its form
    /// or window is closed.
    pub(super) fn follow_go_to(&mut self, ctx: &egui::Context) {
        let Some(went) = &self.went_to else { return };
        if !marks::spotlit(ctx, &went.mark) {
            // something else is rung since
            self.went_to = None;
            return;
        }
        let now = match went.shown {
            In::Form { id, editing, key } => (self.form.as_ref())
                .filter(|f| f.id == id && f.editing == editing)
                .map(|f| f.params[key].clone()),
            In::Machine(setting) => (self.machine_window.as_ref())
                .and_then(|w| w.draft.active())
                .map(|m| setting.of(m)),
            In::Zones(id) => {
                let picked = self.toolpath_pick.picked() == Some(id);
                picked.then(|| self.history.revision().into())
            }
        };
        let seeking = marks::seeking(ctx);
        let Some(went) = &mut self.went_to else {
            return;
        };
        match now {
            // a form settles its own values as it opens (the feeds for its material)
            Some(now) if seeking => went.was = now,
            Some(now) if now == went.was => {}
            _ => return self.stop_ringing(ctx),
        }
        if went.frames == 0 {
            marks::stop_seeking(ctx);
        }
        went.frames = went.frames.saturating_sub(1);
    }
}
