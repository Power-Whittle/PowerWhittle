//! The tool and material lists: loading and saving them, picking a tool for a form and keeping
//! toolpaths' tools up to date.

use super::{Change, CutCraftApp, egui, files};

impl CutCraftApp {
    /// Reads the user's Materials Library (the starter list when there is none); a broken
    /// one is reported, kept on disk and not saved over.
    pub(super) fn load_materials(&mut self) {
        self.load_materials_at(files::materials_path());
    }

    /// [`Self::load_materials`] from `path`.
    pub(super) fn load_materials_at(&mut self, path: Option<std::path::PathBuf>) {
        self.materials_file.at(path);
        if let Some(path) = self.materials_file.path() {
            match files::load_materials(path) {
                Ok(lib) => self.materials = lib,
                Err(e) => {
                    self.status.set_message(&powerwhittle_i18n::tr!(
                        "status-materials-not-saved",
                        error = e.clone()
                    ));
                    self.materials_file.unreadable();
                }
            }
        }
    }

    /// Writes the Materials Library, if it has a file; an error when it could not be
    /// written, or when its file could not be read at start and so is not saved over.
    pub(super) fn save_materials(&self) -> Result<(), String> {
        (self.materials_file).save(&t!("Materials Library"), |p| {
            files::write_creating(p, &self.materials.to_json())
        })
    }

    /// Tools renamed in the Bit Library, (old name, new name): the job's toolpaths that
    /// cut with them take the new name too (one undoable step), so the file still finds the
    /// tool changer slot the tool is loaded in under its new name. Nothing is recalculated.
    /// The status bar says so after `done`.
    pub(super) fn rename_toolpath_tools(&mut self, renamed: &[(String, String)], done: &str) {
        let mut change = Change::builder(&self.doc);
        let mut count = 0;
        for (&id, toolpath) in &self.doc.toolpaths {
            let Some((_, to)) = renamed.iter().find(|(from, _)| *from == toolpath.tool.name) else {
                continue;
            };
            let mut after = toolpath.clone();
            after.tool.name.clone_from(to);
            if let Some(name) = after.params.pointer_mut("/tool/name") {
                *name = to.as_str().into();
            }
            change.replace_toolpath(id, after);
            count += 1;
        }
        if count == 0 {
            return;
        }
        let what = if count == 1 { "toolpath" } else { "toolpaths" };
        self.record(
            Ok(change.finish()),
            &format!("{done}; {count} {what} use the renamed bit's new name"),
        );
    }

    /// Reads the user's bit library; a broken one is reported and left untouched on disk.
    pub(super) fn load_tools(&mut self) {
        self.load_tools_at(files::tool_database_path());
    }

    /// [`Self::load_tools`] from `path`.
    pub(super) fn load_tools_at(&mut self, path: Option<std::path::PathBuf>) {
        self.tools_file.at(path);
        if let Some(path) = self.tools_file.path() {
            match files::load_tools_joining(path) {
                Ok((tools, report)) => {
                    self.tools = tools;
                    // a database from before lasers were a tool type gets the starter laser
                    self.tools.add_laser_if_none();
                    // sizes a bit's copies gave differently, not kept: said once
                    if let Some(first) = report.first() {
                        for line in &report {
                            log::warn!("joining a bit's per-material copies: {line}");
                        }
                        self.status.set_message(&powerwhittle_i18n::tr!(
                            "status-bits-joined",
                            first = first.clone(),
                            more = report.len() - 1
                        ));
                    }
                }
                Err(e) => {
                    self.status.set_message(&powerwhittle_i18n::tr!(
                        "status-tools-not-saved",
                        error = e.clone()
                    ));
                    self.tools_file.unreadable();
                }
            }
        }
    }

    /// The active machine's spindle and feed limits, which feeds by material stay inside
    /// (every value not given when there is no machine).
    pub(super) fn spindle_limits(&self) -> powerwhittle_core::feeds_speeds::SpindleLimits {
        self.machines.active().map_or_else(
            Default::default,
            powerwhittle_machines::Machine::spindle_limits,
        )
    }

    /// A database tool as a toolpath over the selected vectors cuts with it: feeds and
    /// speeds by material for the materials they are on (their layers', else Job Setup's,
    /// the slowest taken), else the active material. For an open toolpath form, over the
    /// vectors it cuts and at the bit's own stepover.
    pub(super) fn pick_tool(&self, name: &str) -> Option<powerwhittle_core::toolpath::Tool> {
        let pick = self.form_material();
        (self.feeds()).pick(name, self.cutting_form(), pick.as_ref(), None)
    }

    /// Copies a database tool, cutting the material under the selection, into the open form,
    /// keeping the pass depth Edit Passes set where the new bit can cut it (said when not).
    pub(super) fn choose_tool(&mut self, name: &str) {
        let picked = self.pick_tool(name);
        if let (Some(form), Some(mut tool)) = (&mut self.form, picked) {
            let before = serde_json::from_value::<powerwhittle_core::toolpath::Tool>(
                form.params["tool"].clone(),
            )
            .ok();
            if let Some(before) = before
                && !super::passes::keep_step(&before, &mut tool)
            {
                self.status.set_message(&powerwhittle_i18n::tr!(
                    "passes-step-dropped",
                    name = tool.name.clone()
                ));
            }
            form.params["tool"] = serde_json::to_value(&tool).expect("tools serialize");
            self.note_fed(&tool);
        }
    }

    /// The Bit Library window, `manager`, with the active machine's tool changer, its
    /// tools loaded with the tools.
    pub(super) fn open_tool_manager(&mut self, mut manager: powerwhittle_tool_database::Manager) {
        manager.library = self.materials.clone();
        manager.spindle = self.spindle_limits();
        manager.changer = self
            .machines
            .active()
            .filter(|m| !m.slots.is_empty())
            .map(|m| powerwhittle_tool_database::Changer {
                machine: m.name.clone(),
                slots: m.slots.clone(),
            });
        // tools loaded before slots set their numbers show those numbers now
        if let Some(changer) = &manager.changer {
            manager.draft.number_by_slots(&changer.slots);
        }
        // what it opens on, slots and all, is as kept: nothing waits for Apply yet
        manager.applied();
        self.tool_manager = Some(manager);
    }

    /// A toolpath form's Select…: the Bit Library as Select Bit, on `current`; its Select
    /// gives the form the tool shown, with its own feeds, speeds and pass depth. A toolpath
    /// form's offers only lasers for a laser toolpath, and only bits for any other.
    pub(super) fn select_tool(&mut self, current: &str) {
        let mut manager = powerwhittle_tool_database::Manager::selecting(&self.tools, current);
        manager.lasers = self
            .form
            .as_ref()
            .filter(|f| f.kind.is_toolpath())
            .map(|f| f.kind.needs() == powerwhittle_core::Needs::Laser);
        self.open_tool_manager(manager);
        self.picking = None;
    }

    /// Select Bit's Select: `name` for what it was opened for (a tool of one of the form's
    /// lists, or a tool changer holder), or else as the open form's tool.
    pub(super) fn selected_tool(&mut self, name: &str) {
        match self.picking.take() {
            Some(super::PickFor::Listed(which, at)) => {
                let picked = self.pick_tool(name);
                if let (Some(form), Some(tool)) = (&mut self.form, picked) {
                    super::put_listed(&mut form.params, which, at, &tool);
                    self.note_fed(&tool);
                }
            }
            Some(super::PickFor::Holder(slot)) => {
                if let Some(machine) = self.machines.active_mut() {
                    machine.load_tool(name, slot);
                }
                self.tool_changer_changed();
            }
            // handled by the Materials Library window
            Some(super::PickFor::Material) => {}
            None => self.choose_tool(name),
        }
    }

    /// The Bit Library, opened on the open form's tool; saving it updates the form.
    pub(super) fn edit_tool(&mut self, ctx: &egui::Context, name: Option<String>) {
        self.invoke(ctx, "tool_database");
        if let Some(manager) = &mut self.tool_manager {
            manager.pick = name
                .and_then(|n| manager.draft.index_of(&n))
                .map(powerwhittle_tool_database::Pick::Tool);
        }
    }

    /// The open form's tool again from the database, after the database changed.
    pub(super) fn refresh_form_tool(&mut self) {
        let name = self
            .form
            .as_ref()
            .and_then(|f| f.params.get("tool")?["name"].as_str().map(str::to_owned));
        if let Some(name) = name.filter(|n| self.tools.get(n).is_some()) {
            let before = self.form.as_ref().and_then(|f| {
                serde_json::from_value::<powerwhittle_core::toolpath::Tool>(
                    f.params["tool"].clone(),
                )
                .ok()
            });
            self.choose_tool(&name);
            if let Some(form) = &mut self.form {
                // a finer stepover set for this toolpath stays
                if let Some(before) = before {
                    for (key, finer) in [
                        ("stepover", before.stepover),
                        ("finish_stepover", before.finish_stepover),
                    ] {
                        let step = &mut form.params["tool"][key];
                        if finer > 0.0 && step.as_f64().is_some_and(|now| finer < now) {
                            *step = finer.into();
                        }
                    }
                }
                form.dirty = true;
            }
        }
        // the form's lists of tools too, with what the database has for them now
        for at in ["/clearance_tools", "/tools", "/rest/after"] {
            let names: Vec<String> = (self.form.as_ref())
                .and_then(|f| f.params.pointer(at)?.as_array())
                .into_iter()
                .flatten()
                .map(|item| item["name"].as_str().unwrap_or_default().to_owned())
                .collect();
            for (i, name) in names.iter().enumerate() {
                let Some(tool) = self.pick_tool(name) else {
                    continue;
                };
                if let Some(item) =
                    (self.form.as_mut()).and_then(|f| f.params.pointer_mut(&format!("{at}/{i}")))
                {
                    *item = serde_json::to_value(&tool).expect("tools serialize");
                }
                if at != "/rest/after" {
                    self.note_fed(&tool);
                }
            }
        }
    }

    /// [`Self::tools_changed`] after the Bit Library's Apply, OK or Select, with the
    /// job's toolpaths following the tools `renamed`: the status bar says what became of
    /// the save (never "saved" when it was not) and then the renamed toolpaths.
    pub(super) fn tools_kept(&mut self, done: &str, renamed: &[(String, String)]) {
        self.tools_changed(done);
        let said = self.status.message.clone();
        self.rename_toolpath_tools(renamed, &said);
        // a warning on the renamed toolpaths still leaves the save's outcome said
        if !self.status.message.starts_with(&said) {
            let message = format!("{said}. {}", self.status.message);
            self.status.set_message(&message);
        }
    }

    /// Writes the bit library, if it has a file, and reports `done` (words in the language
    /// in use, as `t!` or `tr!` gives them) or the failure.
    pub(super) fn tools_changed(&mut self, done: &str) {
        let result = (self.tools_file).save(&t!("Bit library"), |path| {
            files::save_tools(&self.tools, path)
        });
        self.status
            .set_message(&result.map_or_else(|e| e, |()| done.to_owned()));
        // they compare each toolpath's feeds with the bits and materials as they were
        self.forget_save_checks();
    }
}
