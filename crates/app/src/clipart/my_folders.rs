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

/// `name` as a folder's name: trimmed, its spaces single; a `/` puts it inside another
/// (`Gifts / Christmas` is `Gifts/Christmas`); `None` if nothing is left.
fn named(name: &str) -> Option<String> {
    let name = (name.replace('\u{1}', "").split('/'))
        .map(|part| part.split_whitespace().collect::<Vec<_>>().join(" "))
        .filter(|part| !part.is_empty())
        .collect::<Vec<_>>()
        .join("/");
    (!name.is_empty()).then_some(name)
}

/// Folder `name` with a folder `from` in its path (or `from` itself) moved to `to`; `None`
/// when it is not in `from`.
fn moved(name: &str, from: &str, to: &str) -> Option<String> {
    if name == from {
        return Some(to.to_owned());
    }
    let rest = name.strip_prefix(from)?.strip_prefix('/')?;
    Some(format!("{to}/{rest}"))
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

    /// Whether `file` is in folder `name` of My Folders, or in a folder inside it.
    pub fn in_folder_or_inside(&self, file: &Path, name: &str) -> bool {
        self.folders_of(file).any(|f| moved(f, name, "").is_some())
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

    /// Renames folder `from` to `to` on every file in it or in a folder inside it, which
    /// move with it (`to` empty: takes every file out of them, so the folders are gone). The
    /// files themselves are never touched.
    pub fn rename_folder(&mut self, from: &str, to: Option<&str>) -> Result<(), String> {
        let now = super::used::now();
        let records = self
            .saved
            .records
            .values_mut()
            .map(|r| (&mut r.tags, Some(&mut r.changed)));
        let waiting = self.saved.waiting.values_mut().map(|t| (t, None));
        for (tags, changed) in records.chain(waiting) {
            let inside: Vec<String> = (tags.iter())
                .filter(|t| {
                    t.strip_prefix(FOLDER)
                        .is_some_and(|f| moved(f, from, "").is_some())
                })
                .cloned()
                .collect();
            for old in &inside {
                tags.remove(old);
                if let Some(to) = to
                    && let Some(new) = old.strip_prefix(FOLDER).and_then(|f| moved(f, from, to))
                {
                    tags.insert(format!("{FOLDER}{new}"));
                }
            }
            if !inside.is_empty()
                && let Some(changed) = changed
            {
                *changed = now;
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
        let done = name_box(ui, name, &tr!("clipart-new-folder-hint"));
        match done {
            Some(true) => asked = named(name).map(Asked::Make),
            Some(false) => clipart.naming = None,
            None => {}
        }
        if done.is_some() {
            clipart.naming = None;
        }
    }
    let all = with_parents(clipart);
    if all.is_empty() && clipart.naming.is_none() {
        ui.weak(tr!("clipart-my-folders-none"));
    }
    rows(ui, clipart, listing, &all, "", &mut asked);
    if let Some(asked) = asked
        && let Err(e) = act(clipart, asked)
    {
        clipart.trouble = Some(e);
    }
}

/// Every folder of My Folders, with each folder a nested one is in (`Gifts` for
/// `Gifts/Christmas`, even with nothing in `Gifts` itself).
fn with_parents(clipart: &Clipart) -> BTreeSet<String> {
    let mut all = clipart.index.folders();
    all.extend(clipart.view.made_folders.iter().cloned());
    let parents: Vec<String> = (all.iter())
        .flat_map(|f| {
            f.match_indices('/')
                .map(|(at, _)| f[..at].to_owned())
                .collect::<Vec<_>>()
        })
        .collect();
    all.extend(parents);
    all
}

/// The folders directly in `parent` ("" for the top), each with those inside it folded
/// under it: click to look in, drop tiles on to put them in, right-click for more.
fn rows(
    ui: &mut egui::Ui,
    clipart: &mut Clipart,
    listing: &Listing,
    all: &BTreeSet<String>,
    parent: &str,
    asked: &mut Option<Asked>,
) {
    let prefix = if parent.is_empty() {
        String::new()
    } else {
        format!("{parent}/")
    };
    let here: Vec<&String> = (all.iter())
        .filter(|f| {
            f.strip_prefix(&prefix)
                .is_some_and(|rest| !rest.contains('/'))
        })
        .collect();
    for folder in here {
        let leaf = &folder[prefix.len()..];
        if let Some((from, to)) = &mut clipart.renaming
            && from == folder
        {
            match name_box(ui, to, "") {
                Some(true) => {
                    if let Some(to) = named(to) {
                        *asked = Some(Asked::Rename(folder.clone(), format!("{prefix}{to}")));
                    }
                    clipart.renaming = None;
                }
                Some(false) => clipart.renaming = None,
                None => {}
            }
            continue;
        }
        let count = (listing.entries.iter())
            .filter(|e| clipart.index.in_folder_or_inside(&e.file, folder))
            .count();
        let open = clipart.my_folder.as_deref() == Some(folder.as_str());
        let inside = format!("{folder}/");
        let nested = all.iter().any(|f| f.starts_with(&inside));
        let row = |ui: &mut egui::Ui, clipart: &mut Clipart, asked: &mut Option<Asked>| {
            let label = ui
                .selectable_label(open, format!("{leaf} ({count})"))
                .on_hover_hint(tr!("clipart-my-folder-hint"));
            folder_label(&label, clipart, folder, leaf, asked);
        };
        if nested {
            let id = ui.make_persistent_id(("my_folder", folder));
            let mut state = egui::collapsing_header::CollapsingState::load_with_default_open(
                ui.ctx(),
                id,
                false,
            );
            // open while the folder looked in is inside it
            if (clipart.my_folder.as_deref()).is_some_and(|m| m.starts_with(&inside)) {
                state.set_open(true);
            }
            state
                .show_header(ui, |ui| row(ui, clipart, asked))
                .body(|ui| rows(ui, clipart, listing, all, folder, asked));
        } else {
            ui.horizontal(|ui| {
                // lined up with the names of those that fold
                ui.add_space(ui.spacing().indent);
                row(ui, clipart, asked);
            });
        }
    }
}

/// What a folder's name does: click to look in it, drop tiles on it, and its menu.
fn folder_label(
    label: &egui::Response,
    clipart: &mut Clipart,
    folder: &str,
    leaf: &str,
    asked: &mut Option<Asked>,
) {
    if label.clicked() {
        *asked = Some(Asked::Open(folder.to_owned()));
    }
    if let Some(dropped) = label.dnd_release_payload::<PathBuf>() {
        // a tile dragged out of those picked takes them all with it
        let files = if clipart.selected.contains(&dropped) {
            clipart.selected.clone()
        } else {
            vec![(*dropped).clone()]
        };
        *asked = Some(Asked::Put(files, folder.to_owned()));
    }
    label.context_menu(|ui| {
        if ui.button(tr!("clipart-new-folder-inside")).clicked() {
            clipart.naming = Some(format!("{folder}/"));
        }
        if ui.button(tr!("clipart-rename-folder")).clicked() {
            clipart.renaming = Some((folder.to_owned(), leaf.to_owned()));
        }
        if ui
            .button(tr!("clipart-delete-my-folder"))
            .on_hover_hint(tr!("clipart-delete-my-folder-hint"))
            .clicked()
        {
            *asked = Some(Asked::Delete(folder.to_owned()));
        }
    });
}

/// A box to type a folder's name in, with ✔ and ✖ beside it: `Some(true)` once Enter or ✔
/// says the name is done, `Some(false)` once Esc or ✖ says to forget it. The box has the
/// keys when it first shows, and keeps them only while it has them: grabbing them back every
/// frame would undo the Enter that lets them go.
/// The ✔ and ✖ are laid out first, from the right, so the box takes only the room left: a
/// box reaching past its column would widen the pane it is in a little every frame.
fn name_box(ui: &mut egui::Ui, name: &mut String, hint: &str) -> Option<bool> {
    let mut done = None;
    let row = egui::vec2(ui.available_width(), ui.spacing().interact_size.y);
    ui.allocate_ui_with_layout(
        row,
        egui::Layout::right_to_left(egui::Align::Center),
        |ui| {
            if ui
                .small_button("✖")
                .on_hover_hint(tr!("clipart-name-cancel"))
                .clicked()
            {
                done = Some(false);
            }
            if ui
                .small_button("✔")
                .on_hover_hint(tr!("clipart-name-ok"))
                .clicked()
            {
                done = Some(true);
            }
            let field = ui.add(
                egui::TextEdit::singleline(name)
                    .hint_text(hint)
                    .desired_width(ui.available_width()),
            );
            let shown_before =
                ui.data_mut(|d| std::mem::replace(d.get_temp_mut_or(field.id, false), true));
            if !shown_before {
                field.request_focus();
            }
            let (enter, escape) = ui.input(|i| {
                (
                    i.key_pressed(egui::Key::Enter),
                    i.key_pressed(egui::Key::Escape),
                )
            });
            if (field.lost_focus() || field.has_focus()) && enter {
                done = Some(true);
            }
            if (field.lost_focus() || field.has_focus()) && escape {
                done = Some(false);
            }
            if done.is_some() {
                // the next box starts with the keys again
                ui.data_mut(|d| d.remove::<bool>(field.id));
            }
        },
    );
    done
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
            // the folders inside it move with it
            let moving: Vec<String> = (made.iter())
                .filter(|f| moved(f, &from, "").is_some())
                .cloned()
                .collect();
            for f in &moving {
                made.remove(f);
                made.extend(moved(f, &from, &to));
            }
            if !moving.is_empty() {
                clipart.view.save(store.as_deref());
            }
            if let Some(open) = clipart
                .my_folder
                .as_deref()
                .and_then(|o| moved(o, &from, &to))
            {
                clipart.my_folder = Some(open);
            }
            clipart.index.rename_folder(&from, Some(&to))
        }
        Asked::Delete(folder) => {
            let before = made.len();
            made.retain(|f| moved(f, &folder, "").is_none());
            if made.len() != before {
                clipart.view.save(store.as_deref());
            }
            if (clipart.my_folder.as_deref()).is_some_and(|o| moved(o, &folder, "").is_some()) {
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

    /// New Folder, a name typed, then Enter (or ✔): the folder is made. The box used to take
    /// the keys back each frame, so Enter never got through.
    #[test]
    fn a_new_folder_is_made_with_enter_or_the_tick() {
        let ctx = egui::Context::default();
        let none = Listing::default();
        let mut time = 0.0;
        let mut frame = |clipart: &mut Clipart, events: Vec<egui::Event>| {
            time += 0.1;
            let input = egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(400.0, 300.0),
                )),
                time: Some(time),
                events,
                ..Default::default()
            };
            let mut out = ctx.run_ui(input, |ui| {
                egui::CentralPanel::default().show(ui, |ui| section(ui, clipart, &none));
            });
            out.textures_delta.clear();
            // where the ✔ was drawn
            super::super::tests::text_at(&out.shapes, "✔")
        };
        let key = |key| egui::Event::Key {
            key,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: egui::Modifiers::NONE,
        };
        for (name, by_tick) in [("Christmas", false), ("Eagles", true)] {
            let mut clipart = Clipart {
                naming: Some(String::new()),
                ..Clipart::default()
            };
            let tick = frame(&mut clipart, vec![]);
            frame(&mut clipart, vec![egui::Event::Text(name.into())]);
            if by_tick {
                let at = tick.expect("a ✔ beside the box");
                let click = |pressed| egui::Event::PointerButton {
                    pos: at,
                    button: egui::PointerButton::Primary,
                    pressed,
                    modifiers: egui::Modifiers::NONE,
                };
                frame(
                    &mut clipart,
                    vec![egui::Event::PointerMoved(at), click(true)],
                );
                frame(&mut clipart, vec![click(false)]);
            } else {
                frame(&mut clipart, vec![key(egui::Key::Enter)]);
            }
            frame(&mut clipart, vec![]);
            assert!(clipart.naming.is_none(), "the box closes");
            assert!(
                clipart.view.made_folders.contains(name),
                "{name} is made: {:?}",
                clipart.view.made_folders
            );
        }
    }

    /// A folder inside another: looking in the outer one shows the files of both, and
    /// renaming or deleting it takes the one inside along.
    #[test]
    fn folders_inside_folders_move_and_go_with_them() {
        let dir = std::env::temp_dir().join(format!("pw-nested-folders-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let (star, tree) = (dir.join("star.png"), dir.join("tree.png"));
        for (file, edge) in [(&star, 8), (&tree, 9)] {
            image::RgbImage::from_pixel(edge, edge, image::Rgb([200, 0, 0]))
                .save(file)
                .unwrap();
        }
        let png = super::super::tests::importable(&["png"]);
        let mut clipart = Clipart {
            folders: vec![dir.clone()],
            ..Clipart::default()
        };
        clipart.read_now(&png);
        let index = &mut clipart.index;
        index
            .put_in_folder(std::slice::from_ref(&star), "Gifts", true)
            .unwrap();
        let christmas = named("Gifts / Christmas").unwrap();
        assert_eq!(christmas, "Gifts/Christmas");
        index
            .put_in_folder(std::slice::from_ref(&tree), &christmas, true)
            .unwrap();
        assert!(index.in_folder_or_inside(&tree, "Gifts"), "inside Gifts");
        assert!(!index.in_folder(&tree, "Gifts"), "but not in it itself");
        assert!(
            !index.in_folder_or_inside(&tree, "Gift"),
            "whole names only"
        );
        clipart.view.made_folders.insert("Gifts/Birthdays".into());
        clipart.my_folder = Some(christmas);
        act(
            &mut clipart,
            Asked::Rename("Gifts".into(), "Presents".into()),
        )
        .unwrap();
        assert!(clipart.index.in_folder(&tree, "Presents/Christmas"));
        assert!(clipart.index.in_folder(&star, "Presents"));
        assert!(clipart.view.made_folders.contains("Presents/Birthdays"));
        assert_eq!(clipart.my_folder.as_deref(), Some("Presents/Christmas"));
        assert_eq!(
            with_parents(&clipart),
            ["Presents", "Presents/Birthdays", "Presents/Christmas"]
                .map(String::from)
                .into()
        );
        act(&mut clipart, Asked::Delete("Presents".into())).unwrap();
        assert!(with_parents(&clipart).is_empty(), "all gone");
        assert!(clipart.my_folder.is_none());
        assert!(star.is_file() && tree.is_file(), "the files stay");
        std::fs::remove_dir_all(dir).unwrap();
    }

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
