//! The Library's search: every word typed must match the file's name, the names of the
//! folders it is in (under its library folder), its tags or its suggested tags; a word in
//! quotes must match a whole word or tag. Suggested tags come from the file's and folders'
//! names ("0330. Bull.stl" in "Animals" suggests bull and animals), are searched at once,
//! and drawn fainter than tags you gave until you keep them.

use super::Clipart;
use eframe::egui;
use powerwhittle_bug_report::hint::HoverHint as _;
use powerwhittle_i18n::tr;
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};

static SUGGEST: AtomicBool = AtomicBool::new(true);
static ACCEPT: AtomicBool = AtomicBool::new(false);

/// Options ▸ Library ▸ Suggest tags from names and folders, and Accept suggested tags
/// automatically, as set (from Options).
pub fn set_suggestions(suggest: bool, accept: bool) {
    SUGGEST.store(suggest, Ordering::Relaxed);
    ACCEPT.store(accept, Ordering::Relaxed);
}

/// Whether suggested tags are kept as tags as files are first seen.
pub fn accepting() -> bool {
    SUGGEST.load(Ordering::Relaxed) && ACCEPT.load(Ordering::Relaxed)
}

/// Whether suggested tags are kept as tags as they come, from names or from pictures.
pub fn accepting_all() -> bool {
    ACCEPT.load(Ordering::Relaxed)
}

/// Words too common in file and folder names to be worth a tag.
const COMMON: [&str; 40] = [
    "the",
    "and",
    "for",
    "with",
    "from",
    "copy",
    "final",
    "new",
    "old",
    "original",
    "version",
    "ver",
    "rev",
    "edit",
    "edited",
    "fixed",
    "test",
    "draft",
    "file",
    "files",
    "model",
    "models",
    "stl",
    "stls",
    "obj",
    "mesh",
    "relief",
    "reliefs",
    "carving",
    "carvings",
    "clipart",
    "library",
    "download",
    "downloads",
    "export",
    "exported",
    "scaled",
    "small",
    "large",
    "big",
];

/// One word of a search, lower case: in quotes, it must match a whole word or tag.
#[derive(Debug, PartialEq)]
pub struct Word {
    text: String,
    exact: bool,
}

/// The words of `query`: split at spaces, but "quoted words" kept together, exact.
pub fn words(query: &str) -> Vec<Word> {
    let mut words = vec![];
    for (i, part) in query.split('"').enumerate() {
        // between quotes at odd places
        if i % 2 == 1 {
            let text = part.split_whitespace().collect::<Vec<_>>().join(" ");
            if !text.is_empty() {
                words.push(Word {
                    text: text.to_lowercase(),
                    exact: true,
                });
            }
        } else {
            words.extend(part.split_whitespace().map(|w| Word {
                text: w.to_lowercase(),
                exact: false,
            }));
        }
    }
    words
}

/// Whether every one of `words` matches one of `names` (the file's and its folders') or
/// `tags` (given and suggested).
pub fn matches(words: &[Word], names: &[String], tags: &[&str]) -> bool {
    words.iter().all(|word| {
        let whole = |t: &str| t.to_lowercase() == word.text || split(t).any(|w| w == word.text);
        let part = |t: &str| t.to_lowercase().contains(&word.text);
        let hit = |t: &str| if word.exact { whole(t) } else { part(t) };
        names.iter().any(|n| hit(n)) || tags.iter().any(|t| hit(t))
    })
}

/// `text`'s words, lower case: split at anything not a letter or digit.
fn split(text: &str) -> impl Iterator<Item = String> + '_ {
    (text.split(|c: char| !c.is_alphanumeric()))
        .filter(|w| !w.is_empty())
        .map(str::to_lowercase)
}

/// The names searched for `file` in the library folder `root`: its name and the folders
/// it is in under `root`.
pub fn names(file: &Path, root: Option<&Path>) -> Vec<String> {
    let mut names = vec![super::name(file)];
    if let Some(inside) = root.and_then(|r| file.parent()?.strip_prefix(r).ok()) {
        names.extend(inside.iter().map(|f| f.to_string_lossy().into_owned()));
    }
    names
}

/// The tags `names` (a file's, then its folders') suggest: their words, but not numbers,
/// a trailing variant's `_2`, words of fewer than three letters, or common ones.
pub fn suggest(names: &[String]) -> BTreeSet<String> {
    let mut words = BTreeSet::new();
    for (i, name) in names.iter().enumerate() {
        // a file's name without its type
        let name = if i == 0 {
            Path::new(name)
                .file_stem()
                .map_or_default(|s| s.to_string_lossy().into_owned())
        } else {
            name.clone()
        };
        words.extend(split(&name).filter(|w| {
            w.chars().count() >= 3
                && !w.chars().all(|c| c.is_ascii_digit())
                && !COMMON.contains(&w.as_str())
        }));
    }
    words
}

impl Clipart {
    /// The library folder `file` is in.
    pub(super) fn root_of(&self, file: &Path) -> Option<&Path> {
        (self.folders.iter())
            .filter(|r| file.starts_with(r))
            .max_by_key(|r| r.as_os_str().len())
            .map(PathBuf::as_path)
    }

    /// The tags suggested for `file` that it hasn't been given: from its names and folders,
    /// and from its picture (with the ADV-Lib and Tag add-on), each as Options say.
    pub(super) fn suggested(&self, file: &Path) -> Vec<String> {
        let mut suggested = BTreeSet::new();
        if SUGGEST.load(Ordering::Relaxed) {
            suggested = suggest(&names(file, self.root_of(file)));
        }
        if super::recognise::from_pictures()
            && let Some(pictured) = self.index.pictured_of(file)
        {
            suggested.extend(pictured.iter().cloned());
        }
        let given: Vec<String> = self.index.tags_of(file).map(str::to_lowercase).collect();
        suggested
            .into_iter()
            .filter(|s| !given.contains(s))
            .collect()
    }

    /// Whether `entry` is found by the search typed: a set archive's model by its label too.
    pub(super) fn searched_entry(&self, entry: &super::Entry, words: &[Word]) -> bool {
        let label = entry.set.as_ref().map(|s| s.label.as_str());
        self.searched_named(&entry.file, label, words)
    }

    /// Whether `file`, also called `label`, is found by the search typed.
    fn searched_named(&self, file: &Path, label: Option<&str>, words: &[Word]) -> bool {
        if words.is_empty() {
            return true;
        }
        let suggested = self.suggested(file);
        let tags: Vec<&str> = (self.index.tags_of(file))
            .chain(suggested.iter().map(String::as_str))
            .collect();
        let mut names = names(file, self.root_of(file));
        names.extend(label.map(str::to_owned));
        matches(words, &names, &tags)
    }

    /// Keeps the tags suggested for each of `files` as tags.
    pub(super) fn keep_suggestions(&mut self, files: &[PathBuf]) -> Result<(), String> {
        for file in files {
            for tag in self.suggested(file) {
                self.index.add_tag(std::slice::from_ref(file), &tag)?;
            }
        }
        Ok(())
    }
}

/// Keep Suggested Tag, in a file's menu: one of the tags suggested for `files`, or all.
pub(super) fn keep_menu(ui: &mut egui::Ui, clipart: &mut Clipart, files: &[PathBuf]) {
    let suggested: BTreeSet<String> = files.iter().flat_map(|f| clipart.suggested(f)).collect();
    if suggested.is_empty() {
        return;
    }
    let mut kept = None;
    ui.menu_button(tr!("clipart-keep-suggested-tag"), |ui| {
        for tag in &suggested {
            if ui.button(tag).clicked() {
                kept = Some(clipart.index.add_tag(files, tag));
            }
        }
        ui.separator();
        if ui.button(tr!("clipart-keep-all-suggestions")).clicked() {
            kept = Some(clipart.keep_suggestions(files));
        }
    })
    .response
    .on_hover_hint(tr!("clipart-keep-suggested-tag-hint"));
    if let Some(Err(e)) = kept {
        clipart.trouble = Some(e);
    }
}

/// The search box: Ctrl+F puts the cursor in it while the pointer is over the Library.
pub(super) fn search_box(ui: &mut egui::Ui, clipart: &mut Clipart) {
    let field = ui.add(
        egui::TextEdit::singleline(&mut clipart.search)
            .hint_text(tr!("clipart-search-names-folders-and-tags"))
            .desired_width(f32::INFINITY),
    );
    let pointed = ui.ui_contains_pointer();
    if pointed && ui.input_mut(|i| i.consume_key(egui::Modifiers::COMMAND, egui::Key::F)) {
        field.request_focus();
    }
    field.on_hover_hint(tr!("clipart-search-hint"));
}

#[cfg(test)]
mod tests {
    use super::*;

    fn s(v: &[&str]) -> Vec<String> {
        v.iter().map(|&x| x.to_owned()).collect()
    }

    #[test]
    fn quoted_words_kept_together() {
        let w = words(r#"  Eagle "bald  Eagle" "#);
        assert_eq!(
            w,
            [
                Word {
                    text: "eagle".into(),
                    exact: false
                },
                Word {
                    text: "bald eagle".into(),
                    exact: true
                }
            ]
        );
    }

    /// Every word must match somewhere: name, folders, tags; quoted ones as whole words.
    #[test]
    fn all_words_match() {
        let names = s(&["0330. Bull.stl", "Animals", "Farm"]);
        let tags = ["cattle"];
        let hit = |q: &str| matches(&words(q), &names, &tags);
        assert!(hit("bull animals"));
        assert!(hit("farm cattle"));
        assert!(hit("ani"));
        assert!(!hit("bull horse"));
        assert!(hit(r#""bull""#));
        assert!(!hit(r#""bul""#));
        assert!(hit(r#""cattle""#));
        assert!(hit(""));
    }

    /// Suggestions are the name's and folders' words, without numbers, variants' endings,
    /// short or common words.
    #[test]
    fn suggestions() {
        let names = names(
            Path::new("/lib/Animals/Farm animals/0330. Bull_2 relief.stl"),
            Some(Path::new("/lib")),
        );
        assert_eq!(
            names,
            s(&["0330. Bull_2 relief.stl", "Animals", "Farm animals"])
        );
        assert_eq!(
            suggest(&names).into_iter().collect::<Vec<_>>(),
            ["animals", "bull", "farm"]
        );
    }
}
