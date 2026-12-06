//! My Folders: the Library's own folders, to sort files into without moving them on disk. A
//! file is put in one as a hidden tag on its record (as a favourite is), so it is kept by the
//! file's contents in the sidecar, follows the file when renamed, and is shared between
//! computers like its tags; one file can be in several. A folder made and not filled yet is
//! remembered on this computer until something is put in it.

use super::{Clipart, Listing, index::Index};
use eframe::egui;
use powerwhittle_bug_report::hint::HoverHint as _;
use powerwhittle_i18n::tr;
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

/// The start of the hidden tag that puts a file in one of My Folders: not one anybody can
/// type, and never shown as a tag.
const FOLDER: &str = "\u{1}folder:";

/// `name` as a folder's name: trimmed, its spaces single; `None` if nothing is left.
fn named(name: &str) -> Option<String> {
    let name = name
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .replace('\u{1}', "");
    (!name.is_empty()).then_some(name)
}

impl Index {
    /// The folders of My Folders `file` is in, in order.
    pub fn folders_of(&self, file: &Path) -> impl Iterator<Item = &str> {
        (self.tags(file).into_iter().flatten()).filter_map(|t| t.strip_prefix(FOLDER))
    }

    /// Whether `file` is in folder `name` of My Folders.
    pub fn in_folder(&self, file: &Path, name: &str) -> bool {
        self.folders_of(file).any(|f| f == name)
    }

    /// Every folder of My Folders a file is in, in order.
    pub fn folders(&self) -> BTreeSet<String> {
        let records = self.saved.records.values().map(|r| &r.tags);
        (records.chain(self.saved.waiting.values()))
            .flatten()
            .filter_map(|t| t.strip_prefix(FOLDER))
            .map(str::to_owned)
            .collect()
    }

    /// Puts each of `files` in folder `name` (`yes`) or takes it out.
    pub fn put_in_folder(
        &mut self,
        files: &[PathBuf],
        name: &str,
        yes: bool,
    ) -> Result<(), String> {
        let tag = format!("{FOLDER}{name}");
        for file in files {
            if self.in_folder(file, name) != yes {
                let tags = self.tags_mut(file);
                if yes {
                    tags.insert(tag.clone());
                } else {
                    tags.remove(&tag);
                }
                self.tidy(file);
            }
        }
        self.save()
    }

    /// Renames folder `from` to `to` on every file in it (`to` empty: takes every file out
    /// of it, so the folder is gone). The files themselves are never touched.
    pub fn rename_folder(&mut self, from: &str, to: Option<&str>) -> Result<(), String> {
        let (old, new) = (
            format!("{FOLDER}{from}"),
            to.map(|t| format!("{FOLDER}{t}")),
        );
        let now = super::used::now();
        let records = self
            .saved
            .records
            .values_mut()
            .map(|r| (&mut r.tags, Some(&mut r.changed)));
        let waiting = self.saved.waiting.values_mut().map(|t| (t, None));
        for (tags, changed) in records.chain(waiting) {
            if tags.remove(&old) {
                tags.extend(new.clone());
                if let Some(changed) = changed {
                    *changed = now;
                }
            }
        }
        self.save()
    }
}

/// What My Folders asks for.
enum Asked {
    Open(String),
    Put(Vec<PathBuf>, String),
    Rename(String, String),
    Delete(String),
    Make(String),
}

/// My Folders, below the library's folders: each with how many files are in it, to click to
/// look in, drop tiles on to put them in, and right-click to rename or delete; and New Folder.
pub(super) fn section(ui: &mut egui::Ui, clipart: &mut Clipart, listing: &Listing) {
    let mut asked = None;
    ui.horizontal(|ui| {
        ui.strong(tr!("clipart-my-folders"))
            .on_hover_hint(tr!("clipart-my-folders-hint"));
        if clipart.naming.is_none() && ui.small_button(tr!("clipart-new-folder")).clicked() {
            clipart.naming = Some(String::new());
        }
    });
    if let Some(name) = &mut clipart.naming {
        let mut done = None;
        ui.horizontal(|ui| {
            let field = ui.add(
                egui::TextEdit::singleline(name)
                    .hint_text(tr!("clipart-new-folder-hint"))
                    .desired_width(ui.available_width() - 60.0),
            );
            field.request_focus();
            if field.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                done = Some(true);
            }
            if ui.input(|i| i.key_pressed(egui::Key::Escape)) {
                done = Some(false);
            }
        });
        match done {
            Some(true) => asked = named(name).map(Asked::Make),
            Some(false) => clipart.naming = None,
            None => {}
        }
        if done.is_some() {
            clipart.naming = None;
        }
    }
    let mut all = clipart.index.folders();
    all.extend(clipart.view.made_folders.iter().cloned());
    if all.is_empty() && clipart.naming.is_none() {
        ui.weak(tr!("clipart-my-folders-none"));
    }
    for folder in &all {
        let count = (listing.entries.iter())
            .filter(|e| clipart.index.in_folder(&e.file, folder))
            .count();
        let open = clipart.my_folder.as_deref() == Some(folder.as_str());
        if let Some((from, to)) = &mut clipart.renaming
            && from == folder
        {
            let field = ui.text_edit_singleline(to);
            field.request_focus();
            if field.lost_focus() {
                let enter = ui.input(|i| i.key_pressed(egui::Key::Enter));
                if enter && let Some(to) = named(to) {
                    asked = Some(Asked::Rename(folder.clone(), to));
                }
                clipart.renaming = None;
            }
            continue;
        }
        let label = ui
            .selectable_label(open, format!("{folder} ({count})"))
            .on_hover_hint(tr!("clipart-my-folder-hint"));
        if label.clicked() {
            asked = Some(Asked::Open(folder.clone()));
        }
        if let Some(dropped) = label.dnd_release_payload::<PathBuf>() {
            // a tile dragged out of those picked takes them all with it
            let files = if clipart.selected.contains(&dropped) {
                clipart.selected.clone()
            } else {
                vec![(*dropped).clone()]
            };
            asked = Some(Asked::Put(files, folder.clone()));
        }
        label.context_menu(|ui| {
            if ui.button(tr!("clipart-rename-folder")).clicked() {
                clipart.renaming = Some((folder.clone(), folder.clone()));
            }
            if ui
                .button(tr!("clipart-delete-my-folder"))
                .on_hover_hint(tr!("clipart-delete-my-folder-hint"))
                .clicked()
            {
                asked = Some(Asked::Delete(folder.clone()));
            }
        });
    }
    if let Some(asked) = asked
        && let Err(e) = act(clipart, asked)
    {
        clipart.trouble = Some(e);
    }
}

/// Does what My Folders asked.
fn act(clipart: &mut Clipart, asked: Asked) -> Result<(), String> {
    let store = clipart.store.clone();
    let made = &mut clipart.view.made_folders;
    match asked {
        Asked::Open(folder) => {
            clipart.choose(None);
            clipart.my_folder = Some(folder);
            Ok(())
        }
        Asked::Make(folder) => {
            made.insert(folder);
            clipart.view.save(store.as_deref());
            Ok(())
        }
        Asked::Put(files, folder) => {
            // filled, it is kept with its files
            if made.remove(&folder) {
                clipart.view.save(store.as_deref());
            }
            clipart.index.put_in_folder(&files, &folder, true)
        }
        Asked::Rename(from, to) => {
            if made.remove(&from) {
                made.insert(to.clone());
                clipart.view.save(store.as_deref());
            }
            if clipart.my_folder.as_ref() == Some(&from) {
                clipart.my_folder = Some(to.clone());
            }
            clipart.index.rename_folder(&from, Some(&to))
        }
        Asked::Delete(folder) => {
            if made.remove(&folder) {
                clipart.view.save(store.as_deref());
            }
            if clipart.my_folder.as_ref() == Some(&folder) {
                clipart.my_folder = None;
            }
            clipart.index.rename_folder(&folder, None)
        }
    }
}

/// Put in My Folder (one menu of every folder) and, looking in one, Take Out of it; in a
/// file's menu, for `files`.
pub(super) fn menu(ui: &mut egui::Ui, clipart: &mut Clipart, files: &[PathBuf]) {
    let mut all = clipart.index.folders();
    all.extend(clipart.view.made_folders.iter().cloned());
    let mut asked = None;
    ui.menu_button(tr!("clipart-put-in-my-folder"), |ui| {
        for folder in &all {
            let every = files.iter().all(|f| clipart.index.in_folder(f, folder));
            if ui.add_enabled(!every, egui::Button::new(folder)).clicked() {
                asked = Some(Asked::Put(files.to_vec(), folder.clone()));
            }
        }
        if !all.is_empty() {
            ui.separator();
        }
        if ui.button(tr!("clipart-new-folder")).clicked() {
            clipart.naming = Some(String::new());
        }
    });
    if let Some(open) = clipart.my_folder.clone()
        && ui
            .button(tr!("clipart-take-out-of-my-folder", folder = open.as_str()))
            .on_hover_hint(tr!("clipart-take-out-of-my-folder-hint"))
            .clicked()
        && let Err(e) = clipart.index.put_in_folder(files, &open, false)
    {
        clipart.trouble = Some(e);
    }
    if let Some(asked) = asked
        && let Err(e) = act(clipart, asked)
    {
        clipart.trouble = Some(e);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_folders_name_is_trimmed_and_cannot_be_empty_or_hidden() {
        assert_eq!(
            named("  Christmas   gifts "),
            Some("Christmas gifts".into())
        );
        assert_eq!(named("   "), None);
        assert_eq!(named("\u{1}"), None);
    }
}
