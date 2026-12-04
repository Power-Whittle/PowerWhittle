//! How the Library asks for a tile's preview: kept by the file's contents (so a file
//! renamed, moved, or on a share mounted elsewhere keeps it), shared with other computers
//! when the Library index is kept in the library folders, turned as Turn Preview left it;
//! and the larger pop-up preview only once the pointer has rested on a tile.

use super::{Clipart, Entry, index, preview};
use eframe::egui;
use powerwhittle_bug_report::hint::HoverHint as _;
use powerwhittle_i18n::tr;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

/// How long the pointer rests on a tile before its larger preview (which reads the whole
/// file) is made, so passing over tiles doesn't start one for each.
const REST: Duration = Duration::from_millis(350);

impl Clipart {
    /// The [`preview::stamp`] `entry`'s preview is kept by, and how it is made.
    pub(super) fn preview_of(&self, entry: &Entry) -> (u64, preview::How) {
        let turn = self.index.turn_of(&entry.file);
        // a picture beside a model is its preview: kept by that picture, as it was
        let contents = (entry.picture.is_none())
            .then(|| self.index.current_fingerprint(&entry.file, entry.seen))
            .flatten();
        let Some(fingerprint) = contents else {
            let how = preview::How { turn, shared: None };
            return (preview::turned(entry.stamp, turn), how);
        };
        let shared = shared_previews(&self.folders, &entry.file, index::place());
        let stamp = preview::stamp_of_contents(fingerprint.as_str(), turn);
        (stamp, preview::How { turn, shared })
    }

    /// Whether the pointer has rested on `file` long enough for its larger preview; until
    /// it has, asks for a frame when it will have.
    pub(super) fn rested(&mut self, file: &Path, ctx: &egui::Context) -> bool {
        let since = match &self.resting {
            Some((on, since)) if on == file => *since,
            _ => {
                self.resting = Some((file.to_path_buf(), Instant::now()));
                Instant::now()
            }
        };
        match REST.checked_sub(since.elapsed()) {
            Some(left) if !left.is_zero() => {
                ctx.request_repaint_after(left);
                false
            }
            _ => true,
        }
    }
}

/// Where computers share `file`'s preview: in the library folder (of `folders`) it is in,
/// when the Library index is kept there (`place`).
fn shared_previews(
    folders: &[PathBuf],
    file: &Path,
    place: crate::options::IndexPlace,
) -> Option<PathBuf> {
    (place == crate::options::IndexPlace::Folders)
        .then(|| folders.iter().find(|r| file.starts_with(r)))
        .flatten()
        .map(|root| root.join(index::shared::FOLDER).join("previews"))
}

/// Turn Preview, in a file's menu: turn the previews of `files`, show their other side,
/// or put them back as they were first shown.
pub(super) fn turn_menu(ui: &mut egui::Ui, clipart: &mut Clipart, files: &[PathBuf]) {
    let known = files
        .iter()
        .any(|f| clipart.index.fingerprint_of(f).is_some());
    ui.add_enabled_ui(known, |ui| {
        ui.menu_button(tr!("clipart-turn-preview"), |ui| {
            let mut turned = None;
            if ui.button(tr!("clipart-turn-right")).clicked() {
                turned = Some(clipart.index.set_turn(files, |t| t.turned(1)));
            }
            if ui.button(tr!("clipart-turn-left")).clicked() {
                turned = Some(clipart.index.set_turn(files, |t| t.turned(3)));
            }
            if ui
                .button(tr!("clipart-turn-over"))
                .on_hover_hint(tr!("clipart-turn-over-hint"))
                .clicked()
            {
                turned = Some(clipart.index.set_turn(files, preview::Turn::turned_over));
            }
            ui.separator();
            if ui.button(tr!("clipart-turn-back")).clicked() {
                turned = Some(clipart.index.set_turn(files, |_| preview::Turn::default()));
            }
            if let Some(Err(e)) = turned {
                clipart.trouble = Some(e);
            }
        })
        .response
        .on_hover_hint(tr!("clipart-turn-preview-hint"));
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::options::IndexPlace;

    /// A file's preview is kept by its contents: renamed, it keeps the same one; turned, it
    /// gets another. Shared previews go in the library folder's index folder.
    #[test]
    fn kept_by_contents() {
        let dir = std::env::temp_dir().join(format!("pw-thumbs-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let eagle = dir.join("eagle.stl");
        std::fs::write(&eagle, "solid eagle\nendsolid eagle\n").unwrap();
        let stl = super::super::Importable::from(["stl".to_owned()]);
        let mut clipart = Clipart {
            folders: vec![dir.clone()],
            ..Clipart::default()
        };
        let stamp = |clipart: &mut Clipart| {
            clipart.read_now(&stl);
            let (_, _, listing) = clipart.listing.as_ref().unwrap();
            clipart.preview_of(&listing.entries[0]).0
        };
        let before = stamp(&mut clipart);
        std::fs::rename(&eagle, dir.join("bald eagle.stl")).unwrap();
        assert_eq!(stamp(&mut clipart), before);
        let renamed = [dir.join("bald eagle.stl")];
        clipart.index.set_turn(&renamed, |t| t.turned(1)).unwrap();
        assert_ne!(stamp(&mut clipart), before);
        assert_eq!(
            shared_previews(&clipart.folders, &renamed[0], IndexPlace::Folders),
            Some(dir.join(".powerwhittle-library/previews"))
        );
        assert_eq!(
            shared_previews(&clipart.folders, &renamed[0], IndexPlace::Settings),
            None
        );
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
