//! The Library's tags as a tree, below My Folders: every tag the files have (given or
//! suggested) in each of its places in the family tree ([`genus`]: an eagle in Animals ▸
//! Birds and in Patriotic and Military), each place and tag with how many files are in it.
//! Click one to see only those files, wherever the folders are looked in; click it again, or
//! **All Tags**, to see them all. Right-click a tag to put it in another place too.

use super::{Clipart, Listing, TREE_ROWS, genus};
use eframe::egui;
use powerwhittle_bug_report::hint::HoverHint as _;
use powerwhittle_i18n::tr;
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::time::{Duration, Instant};

/// How long the counts are kept before they are counted again: tags change as files are
/// tagged in the background, but counting every file every frame would slow a big library.
const RECOUNT: Duration = Duration::from_secs(2);

/// The tag looked in, and the tags counted.
#[derive(Default)]
pub(super) struct State {
    /// The tag whose files are shown (lower case), or `None`: every file.
    pub picked: Option<String>,
    /// When the tags were counted, of how many files, and each tag (and each tag a nested
    /// one is in) with how many files have it.
    counted: Option<(Instant, usize, BTreeMap<String, usize>)>,
}

/// `places`, each with the places it is in (`a/b/c` also gives `a/b` and `a`).
fn with_parents<'a>(tags: impl Iterator<Item = &'a str>) -> BTreeSet<String> {
    let mut all = BTreeSet::new();
    for tag in tags {
        let parts: Vec<&str> = (tag.split('/'))
            .map(str::trim)
            .filter(|p| !p.is_empty())
            .collect();
        for end in 1..=parts.len() {
            all.insert(parts[..end].join("/"));
        }
    }
    all
}

/// How many files have each tag (or one nested in it), the files' tags given by `tags_of`.
fn count<'a, I>(
    files: impl Iterator<Item = &'a Path>,
    tags_of: impl Fn(&Path) -> I,
) -> BTreeMap<String, usize>
where
    I: IntoIterator<Item = String>,
{
    let mut counts = BTreeMap::new();
    for file in files {
        let tags: Vec<String> = tags_of(file).into_iter().collect();
        for tag in with_parents(tags.iter().map(String::as_str)) {
            *counts.entry(tag).or_default() += 1;
        }
    }
    counts
}

/// Whether a file with `tags` is under tag `picked`: has it, or one nested in it.
fn under<'a>(tags: impl Iterator<Item = &'a str>, picked: &str) -> bool {
    with_parents(tags).contains(picked)
}

impl Clipart {
    /// Where `file`'s tags, given and suggested, sit in the tree: each tag in each of its
    /// places ([`genus::places`]).
    fn every_tag(&self, file: &Path) -> Vec<String> {
        let mut tags: Vec<String> = self.index.tags_of(file).map(str::to_owned).collect();
        tags.extend(self.suggested(file));
        (tags.iter())
            .flat_map(|t| genus::places(t, self.index.families()))
            .collect()
    }

    /// Whether `file` is shown for the tag picked in the tree (any file, when none is).
    pub(super) fn in_picked_tag(&self, file: &Path) -> bool {
        self.tag_tree.picked.as_deref().is_none_or(|picked| {
            let tags = self.every_tag(file);
            under(tags.iter().map(String::as_str), picked)
        })
    }

    /// The tags counted, counted again when the files listed change or a while has passed.
    fn counted(&mut self, listing: &Listing) -> BTreeMap<String, usize> {
        let fresh = (self.tag_tree.counted.as_ref()).is_some_and(|(at, files, _)| {
            *files == listing.entries.len() && at.elapsed() < RECOUNT
        });
        if !fresh {
            let files = listing.entries.iter().map(|e| e.file.as_path());
            let counts = count(files, |f| self.every_tag(f));
            self.tag_tree.counted = Some((Instant::now(), listing.entries.len(), counts));
        }
        (self.tag_tree.counted.as_ref()).map_or_default(|(_, _, c)| c.clone())
    }
}

/// The tree: **Tags**, All Tags, and each tag at the top with those nested in it folded under.
/// Folded at first in the Library panel, where the tiles need the room, and open in Open
/// Large; the tag picked shows beside **Tags** either way, with ✖ to see every file again.
pub(super) fn section(ui: &mut egui::Ui, clipart: &mut Clipart, listing: &Listing) {
    let large = clipart.large_open;
    let id = ui.make_persistent_id(("library_tags", large));
    let state =
        egui::collapsing_header::CollapsingState::load_with_default_open(ui.ctx(), id, large);
    let mut pressed = Pressed::default();
    state
        .show_header(ui, |ui| {
            ui.strong(tr!("clipart-tag-tree"))
                .on_hover_hint(tr!("clipart-tag-tree-hint"));
            if let Some(now) = &clipart.tag_tree.picked {
                ui.label(now);
                if ui
                    .small_button("✖")
                    .on_hover_hint(tr!("clipart-tag-tree-clear"))
                    .clicked()
                {
                    pressed.picked = Some(String::new());
                }
            }
        })
        .body(|ui| {
            // counted only while shown: it reads every file's tags
            let counts = clipart.counted(listing);
            if counts.is_empty() {
                ui.weak(tr!("clipart-tag-tree-none"));
                return;
            }
            let most = if large {
                ui.available_height()
                    .max(ui.spacing().interact_size.y * TREE_ROWS)
            } else {
                ui.spacing().interact_size.y * TREE_ROWS
            };
            egui::ScrollArea::vertical()
                .id_salt("library_tag_tree")
                .max_height(most)
                .auto_shrink([false, true])
                .show(ui, |ui| {
                    let now = clipart.tag_tree.picked.as_deref();
                    if ui
                        .selectable_label(now.is_none(), tr!("clipart-all-tags"))
                        .clicked()
                    {
                        pressed.picked = Some(String::new());
                    }
                    let places = (genus::known_places().into_iter())
                        .chain(clipart.index.families().places())
                        .collect();
                    let tree = Tree {
                        counts: &counts,
                        now,
                        places: &places,
                    };
                    branch(ui, &tree, "", &mut pressed);
                });
        });
    if let Some(picked) = pressed.picked {
        clipart.tag_tree.picked = Some(picked).filter(|p| !p.is_empty());
    }
    if let Some((tag, place, yes)) = pressed.moved {
        if let Err(e) = clipart.index.put_in_family(&tag, &place, yes) {
            clipart.trouble = Some(e);
        }
        // seen in its new place straight away
        clipart.tag_tree.counted = None;
    }
}

/// What the tree shows: each place and tag with its count, the one picked, and every place
/// a tag can be put in.
struct Tree<'a> {
    counts: &'a BTreeMap<String, usize>,
    now: Option<&'a str>,
    places: &'a BTreeSet<String>,
}

/// What was done in the tree.
#[derive(Default)]
struct Pressed {
    /// The place or tag clicked: empty for none (All Tags, or the one picked clicked again).
    picked: Option<String>,
    /// A tag put in a place too (`true`), or taken out of one.
    moved: Option<(String, String, bool)>,
}

/// A tag's menu: Also Put Under any place (or a new one typed), and Take Out of the place
/// it is shown in.
fn tag_menu(
    ui: &mut egui::Ui,
    tree: &Tree<'_>,
    tag: &str,
    parent: &str,
    moved: &mut Option<(String, String, bool)>,
) {
    ui.menu_button(tr!("clipart-tag-put-under"), |ui| {
        egui::ScrollArea::vertical()
            .max_height(400.0)
            .show(ui, |ui| {
                for place in tree.places.iter().filter(|p| *p != parent) {
                    if ui.button(place.replace('/', " ▸ ")).clicked() {
                        *moved = Some((tag.to_owned(), place.clone(), true));
                        ui.close();
                    }
                }
            });
        ui.separator();
        let id = ui.make_persistent_id("new_tag_place");
        let mut typed: String = ui.data_mut(|d| d.get_temp(id).unwrap_or_default());
        let field = ui.add(
            egui::TextEdit::singleline(&mut typed).hint_text(tr!("clipart-tag-new-place-hint")),
        );
        let enter = ui.input(|i| i.key_pressed(egui::Key::Enter));
        let place = (typed.split('/'))
            .map(str::trim)
            .filter(|p| !p.is_empty())
            .collect::<Vec<_>>()
            .join("/");
        if (field.lost_focus() || field.has_focus()) && enter && !place.is_empty() {
            *moved = Some((tag.to_owned(), place, true));
            typed.clear();
            ui.close();
        }
        ui.data_mut(|d| d.insert_temp(id, typed));
    });
    if !parent.is_empty()
        && ui
            .button(tr!(
                "clipart-tag-take-out",
                place = parent.replace('/', " ▸ ")
            ))
            .on_hover_hint(tr!("clipart-tag-take-out-hint"))
            .clicked()
    {
        *moved = Some((tag.to_owned(), parent.to_owned(), false));
    }
}

/// The tags directly in `parent` ("" for the top), each with those in it folded under it.
fn branch(ui: &mut egui::Ui, tree: &Tree<'_>, parent: &str, pressed: &mut Pressed) {
    let (counts, now) = (tree.counts, tree.now);
    let prefix = if parent.is_empty() {
        String::new()
    } else {
        format!("{parent}/")
    };
    let children = (counts.range(prefix.clone()..))
        .take_while(|(tag, _)| tag.starts_with(&prefix))
        .filter(|(tag, _)| !tag[prefix.len()..].contains('/'));
    for (tag, count) in children {
        let name = &tag[prefix.len()..];
        let words = format!("{name} ({count})");
        let inside = format!("{tag}/");
        let nested = (counts.range(inside.clone()..))
            .next()
            .is_some_and(|(t, _)| t.starts_with(&inside));
        let on = now == Some(tag.as_str());
        let mut click = |label: egui::Response| {
            if label.clicked() {
                pressed.picked = Some(if on { String::new() } else { tag.clone() });
            }
            // a tag (not a place): put it somewhere else too, or take it out of here
            if !nested {
                label.context_menu(|ui| tag_menu(ui, tree, name, parent, &mut pressed.moved));
            }
        };
        if nested {
            let id = ui.make_persistent_id(("library_tag", tag));
            // open while the tag picked is in it
            let open = now.is_some_and(|n| n.starts_with(&inside));
            let mut state = egui::collapsing_header::CollapsingState::load_with_default_open(
                ui.ctx(),
                id,
                open,
            );
            if open {
                state.set_open(true);
            }
            state
                .show_header(ui, |ui| click(ui.selectable_label(on, words)))
                .body(|ui| branch(ui, tree, tag, pressed));
        } else {
            ui.horizontal(|ui| {
                // lined up with the names of those that fold
                ui.add_space(ui.spacing().indent);
                click(ui.selectable_label(on, words));
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    /// Each file counted once in each place its tags lead to: an eagle in Animals ▸ Birds
    /// and in Patriotic and Military, a typed nesting as typed, an unknown tag in Unsorted.
    #[test]
    fn a_file_counts_once_in_every_place_its_tags_lead() {
        let files = [
            (PathBuf::from("eagle.stl"), vec!["Eagle", "eagles", "usa"]),
            (PathBuf::from("owl.stl"), vec!["owl"]),
            (PathBuf::from("box.stl"), vec!["Gifts / Kids", "0330"]),
        ];
        let tags_of = |f: &Path| {
            let (_, tags) = files.iter().find(|(p, _)| p == f).unwrap();
            (tags.iter())
                .flat_map(|t| genus::places(t, &genus::Placed::default()))
                .collect::<Vec<_>>()
        };
        let counts = count(files.iter().map(|(p, _)| p.as_path()), tags_of);
        let of = |t: &str| counts.get(t).copied();
        assert_eq!(of("Animals"), Some(2));
        assert_eq!(of("Animals/Birds"), Some(2));
        assert_eq!(of("Animals/Birds/eagle"), Some(1), "eagle and eagles, once");
        assert_eq!(of("Animals/Birds/eagles"), None);
        assert_eq!(of("Patriotic and Military"), Some(1), "the eagle, in both");
        assert_eq!(of("gifts/kids"), Some(1));
        assert_eq!(of("Unsorted/0330"), Some(1));
    }

    #[test]
    fn picking_a_place_shows_the_files_in_it_and_those_inside_it() {
        let eagle = ["Animals/Birds/eagle"];
        assert!(under(eagle.into_iter(), "Animals"));
        assert!(under(eagle.into_iter(), "Animals/Birds"));
        assert!(under(eagle.into_iter(), "Animals/Birds/eagle"));
        assert!(!under(eagle.into_iter(), "Birds"), "only from the top");
        assert!(
            !under(eagle.into_iter(), "Animals/Bird"),
            "whole names only"
        );
    }
}
