//! Machines and posts: loading the machine list, installing machine packages and posts, and their
//! windows.

use super::{CutCraftApp, Dialog, egui, file_dialog, files, filtered_dialog, on_the_desktop};
use powerwhittle_i18n::tr;

impl CutCraftApp {
    /// The active machine's tool changer slots (empty without one), for `[T]`.
    pub(super) fn slots(&self) -> Vec<Option<String>> {
        self.machines.active().map_or_default(|m| m.slots.clone())
    }

    /// Machine Configuration's "Allow auto tool numbering for bits not in the magazine" on
    /// the active machine (off without one).
    pub(super) fn auto_numbers(&self) -> bool {
        self.machines.active().is_some_and(|m| m.auto_numbers)
    }

    /// The number each bit of the job is saved with on the active machine, the same for every
    /// file and every save: see [`powerwhittle_post::BitNumbers`].
    pub(super) fn bit_numbers(&self) -> powerwhittle_post::BitNumbers {
        powerwhittle_post::BitNumbers::of_job(&self.doc, &self.slots(), self.auto_numbers())
    }

    /// Reads the machines and finds the custom posts, kept in the config folder.
    pub(super) fn load_machines(&mut self) {
        let dir = files::config_dir();
        if let Some(path) = dir.as_ref().map(|d| d.join("machines.json")) {
            self.load_machines_at(&path);
        }
        self.posts = powerwhittle_machines::Library::new(dir.map(|d| d.join("posts")));
    }

    /// Reads the machines kept at `path`. One that cannot be read is said, copied aside to
    /// `machines.json.bad`, and never saved over this run: machine changes are not saved
    /// until it is put right or moved away and PowerWhittle is started again.
    pub(super) fn load_machines_at(&mut self, path: &std::path::Path) {
        match powerwhittle_machines::Machines::load(path) {
            Ok(machines) => {
                self.machines = machines;
                self.machines_path = Some(path.to_owned());
                // read well (again, after a restore): changes are saved once more
                self.machines_unsaved = false;
            }
            Err(e) => {
                log::warn!("machines not read: {e}");
                let aside = path.with_extension("json.bad");
                let said = if std::fs::copy(path, &aside).is_ok() {
                    tr!(
                        "status-machines-not-read-copied",
                        error = e.clone(),
                        path = aside.display().to_string()
                    )
                } else {
                    tr!("status-machines-not-read", error = e.clone())
                };
                self.status.set_message(&said);
                self.machines = powerwhittle_machines::Machines::default();
                self.machines_path = None;
                self.machines_unsaved = true;
            }
        }
    }

    /// The active machine's tool changer was loaded differently: the machines are saved,
    /// and each tool now in a slot takes the slot as its bit number.
    pub(super) fn tool_changer_changed(&mut self) {
        // the checks made so far used the slots just changed
        self.forget_save_checks();
        self.machines_changed(&t!("Tool changer changed"));
        let slots = self.machines.active().map_or_default(|m| m.slots.clone());
        if self.tools.number_by_slots(&slots) {
            self.tools_changed(&t!("Tool changer changed; bits numbered by their slots"));
            self.refresh_form_tool();
        }
    }

    /// Writes the machines, if they have a file, and reports `done` (words in the language in
    /// use, as `t!` or `tr!` gives them) or the failure.
    pub(super) fn machines_changed(&mut self, done: &str) {
        if self.machines_unsaved {
            self.status
                .set_message(&tr!("status-machines-not-saved", done = done.to_owned()));
            return;
        }
        let result = self
            .machines_path
            .as_deref()
            .map_or(Ok(()), |path| self.machines.save(path));
        self.status
            .set_message(&result.map_or_else(|e| e, |()| done.to_owned()));
    }

    /// Install Offline Package: the machines in a package file (`machines/` in the repository)
    /// that are not here already by name.
    pub(super) fn install_package(&mut self, path: &std::path::Path) {
        let Some(package) = self.read_package(path) else {
            return;
        };
        let (added, here) = self.machines.install(package);
        self.machines_changed(&installed_machines(added, here));
    }

    /// Machine Configuration's Install Offline Package: the package's machines added to the
    /// machines being edited, kept with Apply or OK like any other edit there.
    pub(super) fn machine_outcome_install(&mut self, path: &std::path::Path) {
        let Some(package) = self.read_package(path) else {
            return;
        };
        let Some(window) = self.machine_window.as_mut() else {
            return self.install_package(path);
        };
        let (added, here) = window.draft.install(package);
        let done = installed_machines(added, here);
        self.status
            .set_message(&tr!("status-apply-or-ok-keeps", done = done));
    }

    /// The machine package at `path`, read; `None` with the status bar saying why not.
    fn read_package(&mut self, path: &std::path::Path) -> Option<powerwhittle_machines::Machines> {
        let package = std::fs::read(path)
            .map_err(|e| crate::messages::could_not_read(path, &e))
            .and_then(|bytes| {
                serde_json::from_slice(&bytes).map_err(|e| {
                    log::warn!("{}: not a machine package ({e})", path.display());
                    crate::messages::not_a_machine_package(path)
                })
            });
        match package {
            Ok(package) => Some(package),
            Err(message) => {
                self.status.set_message(&message);
                None
            }
        }
    }

    /// Install Post-Processor: copied into the custom posts. A machine with no posts yet (or
    /// none at all) takes it, so toolpaths save through it as soon as it is installed.
    pub(super) fn install_post(&mut self, path: &std::path::Path) {
        let entry = match self.posts.install(path) {
            Ok(entry) => entry,
            Err(e) => return self.status.set_message(&e),
        };
        if self.machines.active().is_none() {
            self.machines.add();
        }
        let machine = self.machines.active_mut().expect("a machine was just made");
        if machine.posts.is_empty() {
            machine.posts.push(entry.name.clone());
            let done = tr!(
                "status-post-installed-for",
                post = entry.name.clone(),
                machine = machine.name.clone()
            );
            self.machines_changed(&done);
        } else if entry.name.contains(" (copy ") {
            self.status.set_message(&tr!(
                "status-post-installed-as-copy",
                post = entry.name.clone()
            ));
        } else {
            self.status
                .set_message(&tr!("status-post-installed", post = entry.name.clone()));
        }
    }

    /// The Machine menu's windows, and what they ask for.
    pub(super) fn machine_windows(&mut self, ctx: &egui::Context) {
        let icons = &self.icons;
        let picture = |path: &str| icons.find(path, "").map(|p| icons.image(p));
        let look = powerwhittle_machines::Look { picture: &picture };
        let machine = self.machine_window.as_mut().and_then(|w| {
            w.show(ctx, &self.posts, &look)
                .map(|o| (o, w.draft.clone()))
        });
        let post = self
            .post_window
            .as_mut()
            .and_then(|w| w.show(ctx, &self.posts, &look));
        // capabilities may be corrected there: read again once it is closed, however it is
        if self.post_window.is_some() {
            self.post_caps = std::cell::OnceCell::new();
        }
        if let Some((outcome, draft)) = machine {
            use powerwhittle_machines::MachineOutcome;
            match outcome {
                MachineOutcome::Apply | MachineOutcome::Ok => {
                    self.machines = draft;
                    // the checks made so far used the holder and limits just replaced
                    self.forget_save_checks();
                    if outcome == MachineOutcome::Ok {
                        self.machine_window = None;
                    } else if let Some(w) = &mut self.machine_window {
                        w.applied();
                    }
                    self.machines_changed(&t!("Machines saved"));
                    if self.sync_machine_keep_out() {
                        self.keep_out_changed();
                    }
                }
                MachineOutcome::Cancel => self.machine_window = None,
                MachineOutcome::ManagePosts => {
                    // the machine as edited, not yet applied: the one Select changes
                    self.post_window = Some(powerwhittle_machines::PostManager::for_machine(
                        draft.active(),
                    ));
                }
                MachineOutcome::PickFolder(which) => {
                    if let Some(folder) = file_dialog().pick_folder()
                        && let Some(machine) =
                            (self.machine_window.as_mut()).and_then(|w| w.draft.active_mut())
                    {
                        let kept = crate::clipart::network::kept(&folder).display().to_string();
                        match which {
                            powerwhittle_machines::FolderFor::Programs => {
                                machine.send_to.programs = kept;
                            }
                            powerwhittle_machines::FolderFor::Machine => {
                                machine.send_to.folder = kept;
                            }
                        }
                    }
                }
                MachineOutcome::InstallPackage => {
                    let dialog = filtered_dialog(Dialog::MachinePackage, &self.registry);
                    if let Some(path) = dialog.pick_file() {
                        self.machine_outcome_install(&path);
                    }
                }
                MachineOutcome::ManageFiles => {
                    if let Some(machine) = draft.active() {
                        let (name, send_to) = (machine.name.clone(), machine.send_to.clone());
                        self.open_machine_files(&name, &send_to);
                    }
                }
            }
        }
        if let Some(outcome) = post {
            self.post_outcome(outcome);
        }
    }

    pub(super) fn post_outcome(&mut self, outcome: powerwhittle_machines::PostOutcome) {
        use powerwhittle_machines::PostOutcome;
        match outcome {
            PostOutcome::Install => {
                if let Some(path) =
                    filtered_dialog(Dialog::InstallPostProcessor, &self.registry).pick_file()
                {
                    self.install_post(&path);
                }
            }
            PostOutcome::Select(name) => {
                let wraps = powerwhittle_machines::wraps_for(&self.doc.job);
                let picked = self
                    .posts
                    .load(&name)
                    .ok()
                    .map(|p| p.wraps().map(str::to_owned));
                // into Machine Configuration's edits when it is open, else the machines
                let machines = match &mut self.machine_window {
                    Some(window) => &mut window.draft,
                    None => &mut self.machines,
                };
                if machines.active().is_none() {
                    machines.add();
                }
                let machine = machines.active_mut().expect("a machine was just made");
                if !machine.posts.contains(&name) {
                    machine.posts.push(name.clone());
                }
                // the post picked is the one toolpaths save through from now on
                machine.default_post = Some(name.clone());
                let mut done = tr!(
                    "status-saves-through",
                    machine = machine.name.clone(),
                    post = name.clone()
                );
                // the default is used only for jobs it suits (flat, or wrapping the same
                // side): a job it does not suit saves through the machine's first that does
                if let Some(picked) = picked.filter(|p| p.as_deref() != wraps) {
                    // the post's axis, or `none` for a flat post (an axis is a letter)
                    let axis = picked.unwrap_or_else(|| "none".to_owned());
                    let job = if wraps.is_some() { "yes" } else { "no" };
                    let used = (machine.posts.iter())
                        .find(|n| self.posts.load(n).is_ok_and(|p| p.wraps() == wraps));
                    done = if let Some(used) = used {
                        tr!(
                            "status-saves-other-jobs-through",
                            machine = machine.name.clone(),
                            axis = axis,
                            post = name.clone(),
                            wraps = job,
                            used = used.clone()
                        )
                    } else {
                        tr!(
                            "status-saves-other-jobs-none-suits",
                            machine = machine.name.clone(),
                            axis = axis,
                            post = name.clone(),
                            wraps = job
                        )
                    };
                }
                if self.machine_window.is_some() {
                    self.status.set_message(&tr!(
                        "status-once-machine-configuration-applied",
                        done = done
                    ));
                } else {
                    self.machines_changed(&done);
                }
            }
            PostOutcome::OpenFolder(dir) => {
                on_the_desktop();
                if let Err(e) = files::show_folder(&dir) {
                    self.status.set_message(&format!("{}: {e}", dir.display()));
                }
            }
            PostOutcome::Message(m) => self.status.set_message(&m),
            PostOutcome::Close => self.post_window = None,
        }
    }
}

/// The active machine's bed, width and height (none without a machine).
pub(super) fn bed(machines: &powerwhittle_machines::Machines) -> [f64; 2] {
    machines.active().map_or_default(|m| [m.width, m.height])
}

/// What Install Offline Package did: `added` machines, `here` already here by name.
pub(super) fn installed_machines(added: usize, here: usize) -> String {
    tr!("status-installed-machines", added = added, here = here)
}
