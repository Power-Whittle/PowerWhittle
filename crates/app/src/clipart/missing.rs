//! Missing and damaged files in the Library tab: the greyed tile of a file that is gone,
//! with Find It Again, Locate Last Folder and Forget; the red mark on a damaged one; and
//! Check This File, which reads files through in the background.

use super::index::{Damage, health};
use super::{Clipart, Entry, Kind, Picked, network, preview};
use eframe::egui;
use powerwhittle_bug_report::hint::HoverHint as _;
use powerwhittle_i18n::tr;
use std::path::{Path, PathBuf};
use std::sync::mpsc;

/// Files read through by Check This File, and what was found.
pub type Checks = Vec<(PathBuf, health::Checked)>;

/// `kept` (a path as the index keeps it) as it is on this computer: under the library
/// folder in `roots` it is in, as that folder is mounted now.
pub fn here(kept: &Path, roots: &[PathBuf]) -> PathBuf {
    for root in roots {
        if let Ok(rest) = kept.strip_prefix(network::kept(root)) {
            return root.join(rest);
        }
    }
    kept.to_path_buf()
}

/// The tile of a missing file, last seen at `file`.
pub fn entry(file: PathBuf) -> Entry {
    let extension = preview::extension(&file);
    let kind = if preview::MODELS.contains(&extension.as_str()) {
        Kind::Model
    } else if super::BITMAPS.contains(&extension.as_str()) {
        Kind::Picture
    } else {
        Kind::Drawing
    };
    Entry {
        file,
        picture: None,
        stamp: 0,
        kind,
        seen: None,
        missing: true,
        set: None,
    }
}

/// What a check found, in words: one file named, or how many of many were damaged.
fn found(checks: &[(PathBuf, health::Checked)]) -> String {
    let [(file, checked)] = checks else {
        let damaged = checks.iter().filter(|(_, c)| c.damage.is_some()).count();
        return tr!(
            "clipart-checked-many",
            count = checks.len(),
            damaged = damaged
        );
    };
    if let Some(damage) = checked.damage {
        return tr!(
            "clipart-checked-damaged",
            name = super::name(file),
            trouble = says(damage)
        );
    }
    tr!(
        "clipart-checked-fine",
        name = super::name(file),
        triangles = checked.triangles,
        open = checked.open_edges
    )
}

/// What is wrong with a damaged file, and how to put it right.
pub fn says(damage: Damage) -> String {
    tr!(damage.key())
}

impl Clipart {
    /// Check This File: reads `files` through in the background, and keeps what is found.
    pub(super) fn check(&mut self, ctx: &egui::Context, files: Vec<PathBuf>) {
        let (send, receive) = mpsc::channel();
        let ctx = ctx.clone();
        let started = powerwhittle_core::work::background("library check", move || {
            let checks: Checks = (files.into_iter())
                .map(|f| {
                    let checked = health::thorough(&f);
                    (f, checked)
                })
                .collect();
            let _ = send.send(checks);
            ctx.request_repaint();
        });
        if started.is_ok() {
            self.checking = Some(receive);
            self.trouble = Some(tr!("clipart-checking"));
        }
    }

    /// Takes in the files checked, once they are: keeps what was found, and says so.
    pub(super) fn checked(&mut self) {
        let Some(checks) = self.checking.as_ref().and_then(|r| r.try_recv().ok()) else {
            return;
        };
        self.checking = None;
        for (file, checked) in &checks {
            self.index.set_damage(file, checked.damage);
        }
        self.trouble = Some(found(&checks));
    }

    /// Find It Again: looks through `folder` for the missing file last seen at `last`, by
    /// its contents. Found outside the library, its folder is added to the library so the
    /// file (and its tags) shows again. Says what happened.
    pub fn find_again(&mut self, last: &Path, folder: &Path) -> String {
        let kept = network::kept(last);
        let Some(found) = self.index.find_in(&kept, folder) else {
            return tr!(
                "clipart-not-found-in",
                name = super::name(last),
                folder = folder.display().to_string()
            );
        };
        let inside = self.folders.iter().any(|f| found.starts_with(f));
        if !inside
            && let Some(parent) = found.parent()
            && let Err(e) = self.add(parent.to_path_buf())
        {
            return e;
        }
        self.again = true;
        tr!("clipart-found-at", place = found.display().to_string())
    }
}

/// The right-click menu of a missing file's tile.
pub(super) fn menu(ui: &mut egui::Ui, clipart: &mut Clipart, file: &Path) -> Option<Picked> {
    let mut picked = None;
    if ui
        .button(tr!("clipart-find-it-again"))
        .on_hover_hint(tr!("clipart-find-it-again-hint"))
        .clicked()
    {
        picked = Some(Picked::FindAgain(file.to_path_buf()));
    }
    let folder = file.parent().filter(|f| f.is_dir());
    if ui
        .add_enabled(
            folder.is_some(),
            egui::Button::new(tr!("clipart-locate-last-folder")),
        )
        .on_hover_hint(tr!("clipart-locate-last-folder-hint"))
        .clicked()
        && let Some(folder) = folder
    {
        picked = Some(Picked::ShowFolder(folder.to_path_buf()));
    }
    ui.separator();
    if ui
        .button(tr!("clipart-forget"))
        .on_hover_hint(tr!("clipart-forget-hint"))
        .clicked()
    {
        if let Err(e) = clipart.index.forget_missing(&network::kept(file)) {
            clipart.trouble = Some(e);
        }
        clipart.again = true;
    }
    picked
}

/// Check This File, in a file's menu: reads `files` through.
pub(super) fn check_button(
    ui: &mut egui::Ui,
    clipart: &mut Clipart,
    files: &[PathBuf],
    label: String,
) {
    let busy = clipart.checking.is_some();
    if ui
        .add_enabled(!busy, egui::Button::new(label))
        .on_hover_hint(tr!("clipart-check-hint"))
        .clicked()
    {
        clipart.check(ui.ctx(), files.to_vec());
    }
}

/// The red mark in the corner of a damaged file's tile.
pub(super) fn mark(ui: &egui::Ui, tile: egui::Rect) {
    let radius = ui.spacing().interact_size.y / 4.0;
    let at = tile.right_top() + egui::vec2(-radius * 1.6, radius * 1.6);
    let painter = ui.painter();
    painter.circle_filled(at, radius, ui.visuals().error_fg_color);
    painter.text(
        at,
        egui::Align2::CENTER_CENTER,
        "!",
        egui::FontId::proportional(radius * 1.6),
        ui.visuals().extreme_bg_color,
    );
}

/// The greyed tile of a missing file: pick it, or right-click it to find it again, show
/// the folder it was in, or forget it. It can't be dragged or added to the job.
pub(super) fn tile(ui: &mut egui::Ui, clipart: &mut Clipart, tile: &super::Tile) -> Option<Picked> {
    let file = &tile.entry.file;
    let chosen = clipart.selected.contains(file);
    let size = egui::vec2(tile.edge, tile.edge);
    let words = egui::RichText::new(tr!("clipart-missing")).weak();
    let thumbnail = ui.add_sized(size, egui::Button::new(words).selected(chosen));
    let caption = ui.add(
        egui::Label::new(egui::RichText::new(super::name(file)).small().weak())
            .truncate()
            .sense(egui::Sense::click()),
    );
    let mut picked = None;
    for response in [&thumbnail, &caption] {
        if response.clicked() || response.secondary_clicked() {
            clipart.click(file, false, false, tile.order);
        }
        powerwhittle_bug_report::context_menu(response, |ui| {
            if let Some(p) = menu(ui, clipart, file) {
                picked = Some(p);
            }
        });
    }
    let last = file
        .parent()
        .map_or_else(String::new, |p| p.display().to_string());
    for response in [thumbnail, caption] {
        response.on_hover_ui(|ui| {
            ui.strong(super::name(file));
            ui.weak(tr!("clipart-missing-hint", place = last.clone()));
        });
    }
    picked
}
