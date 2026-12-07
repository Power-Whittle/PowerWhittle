//! The Library's tags as a tree, below My Folders: every tag the files have (given or
//! suggested), nested by `/` (`animals/birds/eagle` sits in **animals ▸ birds**), each with
//! how many files have it or one inside it. Click a tag to see only those files, wherever
//! the folders are looked in; click it again, or **All Tags**, to see them all.

use super::{Clipart, Listing, TREE_ROWS};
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

/// `tags`, each with the tags it is nested in (`a/b/c` also gives `a/b` and `a`), lower case
/// and without spaces round each `/`.
fn with_parents<'a>(tags: impl Iterator<Item = &'a str>) -> BTreeSet<String> {
    let mut all = BTreeSet::new();
    for tag in tags {
        let parts: Vec<String> = (tag.split('/'))
            .map(|p| p.trim().to_lowercase())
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
    /// `file`'s tags, given and suggested.
    fn every_tag(&self, file: &Path) -> Vec<String> {
        let mut tags: Vec<String> = self.index.tags_of(file).map(str::to_owned).collect();
        tags.extend(self.suggested(file));
        tags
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
    let mut picked = None;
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
                    picked = Some(String::new());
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
                        picked = Some(String::new());
                    }
                    branch(ui, &counts, "", now, &mut picked);
                });
        });
    if let Some(picked) = picked {
        clipart.tag_tree.picked = Some(picked).filter(|p| !p.is_empty());
    }
}

/// The tags directly in `parent` ("" for the top), each with those in it folded under it.
/// `picked` is set to the tag clicked: empty for none (All Tags, or the one picked again).
fn branch(
    ui: &mut egui::Ui,
    counts: &BTreeMap<String, usize>,
    parent: &str,
    now: Option<&str>,
    picked: &mut Option<String>,
) {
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
                *picked = Some(if on { String::new() } else { tag.clone() });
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
                .body(|ui| branch(ui, counts, tag, now, picked));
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

    #[test]
    fn a_nested_tag_counts_in_the_tags_it_is_in() {
        let files = [
            (
                PathBuf::from("eagle.stl"),
                vec!["Animals/Birds/Eagle", "usa"],
            ),
            (PathBuf::from("owl.stl"), vec!["animals / birds / owl"]),
            (PathBuf::from("bear.stl"), vec!["animals/bear", "animals"]),
        ];
        let tags_of = |f: &Path| {
            let (_, tags) = files.iter().find(|(p, _)| p == f).unwrap();
            tags.iter().map(|t| (*t).to_owned()).collect::<Vec<_>>()
        };
        let counts = count(files.iter().map(|(p, _)| p.as_path()), tags_of);
        let of = |t: &str| counts.get(t).copied();
        assert_eq!(of("animals"), Some(3), "each file once, however many tags");
        assert_eq!(of("animals/birds"), Some(2));
        assert_eq!(of("animals/birds/eagle"), Some(1));
        assert_eq!(of("animals/bear"), Some(1));
        assert_eq!(of("usa"), Some(1));
        assert_eq!(counts.len(), 6);
    }

    #[test]
    fn picking_a_tag_shows_the_files_in_it_and_those_nested_in_it() {
        let eagle = ["Animals/Birds/Eagle"];
        assert!(under(eagle.into_iter(), "animals"));
        assert!(under(eagle.into_iter(), "animals/birds"));
        assert!(under(eagle.into_iter(), "animals/birds/eagle"));
        assert!(!under(eagle.into_iter(), "birds"), "only from the top");
        assert!(
            !under(eagle.into_iter(), "animals/bird"),
            "whole names only"
        );
    }
}
