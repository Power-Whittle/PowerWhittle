//! Restoring a backup: Help ▸ Restore Settings… picks a backup file, and each backup on
//! Options ▸ Backups has Restore…. Both open a preview of each part (what the backup holds
//! against what is here now) with Skip, Merge or Replace for it. Restore makes a backup of how
//! things are first, restores, then reads again what it restored, so it is used straight away.

use super::super::{CutCraftApp, egui};
use super::when;
use powerwhittle_backup::{Look, Opened, Part, Plan, Reason, Way};
use powerwhittle_bug_report::hint::HoverHint;
use powerwhittle_i18n::tr;
use std::path::{Path, PathBuf};

/// The preview of the backup being restored, and the ways chosen.
pub(in super::super) struct Restoring {
    /// The backup read whole: restored from these bytes, whatever happens to its file.
    opened: Opened,
    /// Each part it holds against what is here, when it was opened.
    looks: Vec<Look>,
    plan: Plan,
}

/// The parts PowerWhittle only reads at start: restored, they are used once it starts again.
const READ_AT_START: [Part; 2] = [Part::Library, Part::Gadgets];

/// The way a part starts at: nothing, when the backup holds nothing of it or it cannot be
/// restored; else Merge where it merges, keeping what is here, and Replace for the settings.
fn first_way(look: &Look) -> Way {
    if look.in_backup == 0 {
        Way::Skip
    } else if look.ways.contains(&Way::Merge) {
        Way::Merge
    } else {
        look.ways.last().copied().unwrap_or(Way::Skip)
    }
}

/// The parts' names, one after another, in the language in use.
fn named(parts: &[Part]) -> String {
    parts
        .iter()
        .map(|p| tr!(p.key()))
        .collect::<Vec<_>>()
        .join(", ")
}

impl CutCraftApp {
    /// Help ▸ Restore Settings…: asks for a backup file, starting in the backups folder, then
    /// shows its preview.
    pub(in super::super) fn choose_backup_to_restore(&mut self) {
        let mut dialog = super::super::dialogs::filtered_dialog(
            crate::file_filters::Dialog::OpenBackup,
            &self.registry,
        );
        if let Some(folder) = self.automatic_backups().map(|a| a.folder())
            && folder.is_dir()
        {
            dialog = dialog.set_directory(folder);
        }
        if let Some(file) = dialog.pick_file() {
            self.open_restore(&file);
        }
    }

    /// Reads the backup `file` whole and shows its preview. One that is not a backup, or is
    /// damaged, is refused here: the status bar says why and nothing changes.
    pub(in super::super) fn open_restore(&mut self, file: &Path) {
        let Some(config) = self.backups.config.clone() else {
            self.status.set_message(&tr!(
                "backup-not-restored",
                why = tr!("backup-no-settings-folder")
            ));
            return;
        };
        match powerwhittle_backup::open(file) {
            Ok(opened) => {
                log::info!("Opened the backup {} to restore", file.display());
                let looks = opened.preview(&config);
                let plan = Plan {
                    ways: looks.iter().map(|l| (l.part, first_way(l))).collect(),
                    secrets: false,
                };
                self.backups.restoring = Some(Restoring {
                    opened,
                    looks,
                    plan,
                });
            }
            Err(e) => {
                log::error!("Backup {} not opened to restore: {e}", file.display());
                self.status
                    .set_message(&tr!("backup-not-restored", why = e.to_string()));
            }
        }
    }

    /// Whether Restore Settings' preview is open.
    #[cfg(test)]
    pub(in super::super) fn restoring(&self) -> bool {
        self.backups.restoring.is_some()
    }

    /// Picks `way` for `part` in the preview, as its Skip, Merge or Replace does.
    #[cfg(test)]
    pub(in super::super) fn restore_way(&mut self, part: Part, way: Way) {
        if let Some(restoring) = &mut self.backups.restoring {
            restoring.plan.ways.insert(part, way);
        }
    }

    /// Restore Settings' preview, while it is open.
    pub(in super::super) fn restore_window(&mut self, ctx: &egui::Context) {
        let Some(restoring) = self.backups.restoring.as_mut() else {
            return;
        };
        let mut open = true;
        let id = egui::Id::unique("restore_settings");
        let size = egui::vec2(620.0, 520.0);
        let title = tr!("backup-restore-title");
        let pressed = powerwhittle_bug_report::dialog(ctx, id, &title, size, &mut open, |ui| {
            preview_ui(ui, restoring)
        })
        .flatten();
        match pressed {
            Some(true) => {
                if let Some(restoring) = self.backups.restoring.take() {
                    self.restore(ctx, &restoring);
                }
            }
            Some(false) => self.backups.restoring = None,
            None if !open => self.backups.restoring = None,
            None => {}
        }
    }

    /// Restore: a backup of how things are first (nothing is restored without one), then the
    /// parts as chosen, then each read again.
    fn restore(&mut self, ctx: &egui::Context, restoring: &Restoring) {
        let Some(config) = self.backups.config.clone() else {
            return;
        };
        powerwhittle_bug_report::logs::step("Restore Settings");
        if let Err(e) = self.try_back_up_before(Reason::BeforeRestore) {
            log::error!("Not restored: no backup of the settings as they are: {e}");
            self.status
                .set_message(&tr!("backup-restore-no-backup-first", why = e.to_string()));
            return;
        }
        match restoring.opened.restore(&config, &restoring.plan) {
            Ok(parts) => {
                log::info!("Restored from a backup: {parts:?}");
                self.read_restored(ctx, &config, &parts);
                let later: Vec<Part> = parts
                    .iter()
                    .copied()
                    .filter(|p| READ_AT_START.contains(p))
                    .collect();
                let message = if later.is_empty() {
                    tr!("backup-restored", parts = named(&parts))
                } else {
                    tr!(
                        "backup-restored-restart",
                        parts = named(&parts),
                        later = named(&later)
                    )
                };
                self.status.set_message(&message);
            }
            Err(e) => {
                log::error!("Not restored: {e}");
                self.status
                    .set_message(&tr!("backup-not-restored", why = e.to_string()));
            }
        }
        self.backups.listed = None;
    }

    /// Reads again the `parts` just restored into `config`, so nothing kept in memory is
    /// saved over them and the app uses them now. Templates, brushes, textures and fonts are
    /// read each time they are used; the Library's folders and My Gadgets only at start.
    fn read_restored(&mut self, ctx: &egui::Context, config: &Path, parts: &[Part]) {
        for part in parts {
            match part {
                Part::Settings => self.read_restored_settings(ctx, config),
                Part::Machines => {
                    self.load_machines_at(&config.join("machines.json"));
                    self.posts = powerwhittle_machines::Library::new(Some(config.join("posts")));
                }
                Part::BitLibrary => self.load_tools_at(Some(config.join("tools.json"))),
                Part::Materials => self.load_materials_at(Some(config.join("materials.json"))),
                Part::Words => self.spelling.words_restored(Some(config.join("words.txt"))),
                Part::Templates
                | Part::Brushes
                | Part::Library
                | Part::Gadgets
                | Part::AddOns
                | Part::UnsignedAllowed => {}
            }
        }
    }

    /// The options and job times restored, used as Options' Apply uses them (theme, title
    /// bar, language, icons, checks...), with the restored toolbars and Favourites, which
    /// Apply would otherwise keep as they were. The Options window's changes not applied are
    /// dropped, so its Apply cannot put back what was there.
    fn read_restored_settings(&mut self, ctx: &egui::Context, config: &Path) {
        let path = config.join("options.json");
        let read = std::fs::read(&path).map_or_else(
            |_| crate::options::Read::default(),
            |bytes| crate::options::Options::read_bytes(&bytes),
        );
        let options = read.options;
        self.options.toolbars.clone_from(&options.toolbars);
        self.options.favourites.clone_from(&options.favourites);
        self.options_path = Some(path);
        self.options_editor.window.take_changes();
        self.options_changed(ctx, options);
        if let Some(message) = crate::options::load_message(&read.unread, read.tampered) {
            self.status.set_message(&message);
        }
        let times: PathBuf = config.join("job-times.json");
        powerwhittle_core::eta::set_history(powerwhittle_core::eta::History::load(&times));
        self.job_times_path = Some(times);
    }
}

/// The preview: when and why the backup was made, each part with what it holds in the backup
/// and here and its ways, the secrets box, then Restore and Cancel. `Some(true)` for Restore,
/// `Some(false)` for Cancel.
fn preview_ui(ui: &mut egui::Ui, restoring: &mut Restoring) -> Option<bool> {
    let manifest = &restoring.opened.manifest;
    ui.label(tr!(
        "backup-restore-intro",
        when = when(manifest.created),
        why = tr!(manifest.reason.key()),
        version = manifest.app_version.clone()
    ));
    ui.add_space(6.0);
    egui::Grid::new("restore_parts")
        .striped(true)
        .show(ui, |ui| {
            ui.strong(tr!("backup-restore-part"));
            ui.strong(tr!("backup-restore-in-backup"));
            ui.strong(tr!("backup-restore-here"));
            for way in [Way::Skip, Way::Merge, Way::Replace] {
                ui.strong(tr!(way.key()))
                    .on_hover_hint(tr!(&format!("{}.tooltip", way.key())));
            }
            ui.end_row();
            for look in &restoring.looks {
                part_row(ui, look, &mut restoring.plan);
                ui.end_row();
            }
        });
    let settings = restoring.plan.ways.get(&Part::Settings) == Some(&Way::Replace);
    if restoring.opened.has_secrets() && settings {
        ui.add_space(4.0);
        ui.checkbox(&mut restoring.plan.secrets, tr!("backup-restore-secrets"))
            .on_hover_hint(tr!("backup-restore-secrets.tooltip"));
    }
    ui.add_space(4.0);
    ui.label(tr!("backup-restore-backed-up-first"));
    ui.add_space(8.0);
    let mut pressed = None;
    let any = restoring.plan.ways.values().any(|w| *w != Way::Skip);
    ui.horizontal(|ui| {
        let restore = ui
            .add_enabled(any, egui::Button::new(tr!("backup-restore")))
            .on_hover_hint(tr!("backup-restore.tooltip"));
        if restore.clicked() {
            pressed = Some(true);
        }
        if ui.button(tr!("backup-cancel")).clicked() {
            pressed = Some(false);
        }
    });
    pressed
}

/// One part's row: its name, what it holds in the backup and here, and a choice of each way
/// it offers (the others greyed). A part that only shows says why.
fn part_row(ui: &mut egui::Ui, look: &Look, plan: &mut Plan) {
    let part = look.part;
    let about =
        only_shown(part).map_or_else(|| tr!(&format!("{}.tooltip", part.key())), |why| tr!(why));
    ui.label(tr!(part.key())).on_hover_hint(about);
    ui.label(look.in_backup.to_string());
    if look.not_here > 0 {
        ui.label(tr!(
            "backup-restore-here-count",
            here = look.here,
            missing = look.not_here
        ));
    } else {
        ui.label(look.here.to_string());
    }
    let chosen = plan.ways.entry(part).or_insert(Way::Skip);
    for way in [Way::Skip, Way::Merge, Way::Replace] {
        let offered = look.ways.contains(&way) && (way == Way::Skip || look.in_backup > 0);
        let hint = if look.ways.contains(&way) {
            tr!(&format!("{}.tooltip", way.key()))
        } else {
            tr!(only_shown(part).unwrap_or("backup-restore-way-not-offered"))
        };
        ui.add_enabled_ui(offered, |ui| {
            ui.radio_value(chosen, way, "")
                .on_hover_hint(hint.clone())
                .on_disabled_hover_text(hint);
        });
    }
}

/// Why a part is shown and never restored, as its words' key.
fn only_shown(part: Part) -> Option<&'static str> {
    match part {
        Part::AddOns => Some("backup-restore-add-ons-shown"),
        Part::UnsignedAllowed => Some("backup-restore-unsigned-shown"),
        Part::Settings
        | Part::Machines
        | Part::BitLibrary
        | Part::Materials
        | Part::Templates
        | Part::Brushes
        | Part::Gadgets
        | Part::Library
        | Part::Words => None,
    }
}
