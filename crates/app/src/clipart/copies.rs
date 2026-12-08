//! Duplicates: files with the same contents, shown together by Show ▸ Duplicates, or one
//! file's copies by Show Its Copies. Files sharing a fingerprint are read whole in the
//! background to be sure before they are called copies. Nothing is deleted for being one.

use super::{Clipart, Entry, Show, index};
use eframe::egui;
use powerwhittle_bug_report::hint::HoverHint as _;
use powerwhittle_i18n::tr;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::mpsc;

/// Files sharing a fingerprint, and the sets of them found the same when read whole.
type Confirmed = Vec<(Vec<PathBuf>, Vec<Vec<PathBuf>>)>;

/// What has been read whole, and what is being.
#[derive(Default)]
pub struct Copies {
    /// By the files that shared a fingerprint (in order): the sets found the same.
    known: HashMap<Vec<PathBuf>, Vec<Vec<PathBuf>>>,
    reading: Option<mpsc::Receiver<Confirmed>>,
}

impl Clipart {
    /// Of `here`, the files that are copies of another: each with the number of its set,
    /// for keeping copies together (only `of`'s set, when looking at one file's copies);
    /// and whether files are still being read to be sure. Files sharing a fingerprint not
    /// read whole yet are read in the background.
    pub(super) fn copies(
        &mut self,
        ctx: &egui::Context,
        here: &[&Entry],
    ) -> (HashMap<PathBuf, usize>, bool) {
        if let Some(read) = self.copies.reading.as_ref().and_then(|r| r.try_recv().ok()) {
            self.copies.reading = None;
            self.copies.known.extend(read);
        }
        let mut alike: HashMap<&index::Fingerprint, Vec<PathBuf>> = HashMap::new();
        for entry in here.iter().filter(|e| !e.missing) {
            if let Some(print) = self.index.fingerprint_of(&entry.file) {
                alike.entry(print).or_default().push(entry.file.clone());
            }
        }
        let mut sets = HashMap::new();
        let mut unread = vec![];
        let mut groups: Vec<Vec<PathBuf>> = alike.into_values().filter(|g| g.len() > 1).collect();
        for group in &mut groups {
            group.sort();
        }
        groups.sort();
        for group in groups {
            let Some(found) = self.copies.known.get(&group) else {
                unread.push(group);
                continue;
            };
            for set in found {
                if self.copies_of.as_ref().is_none_or(|of| set.contains(of)) {
                    let n = sets.len();
                    sets.extend(set.iter().map(|f| (f.clone(), n)));
                }
            }
        }
        let busy = !unread.is_empty();
        if busy && self.copies.reading.is_none() {
            self.read_whole(ctx, unread);
        }
        (sets, busy)
    }

    /// Reads `groups` whole in the background, to find which files are copies.
    fn read_whole(&mut self, ctx: &egui::Context, groups: Vec<Vec<PathBuf>>) {
        let (send, receive) = mpsc::channel();
        let ctx = ctx.clone();
        let started = powerwhittle_core::work::background("library copies", move || {
            let read: Confirmed = (groups.into_iter())
                .map(|g| {
                    // read whole: in turn with the Library's other file work
                    let sets = super::limits::in_turn(|| index::confirm(&g));
                    (g, sets)
                })
                .collect();
            let _ = send.send(read);
            ctx.request_repaint();
        });
        if started.is_ok() {
            self.copies.reading = Some(receive);
        }
    }

    /// Whether another file the Library knows has `file`'s fingerprint.
    fn has_copies(&self, file: &Path) -> bool {
        let Some(print) = self.index.fingerprint_of(file) else {
            return false;
        };
        (self.index.saved.files.values())
            .filter(|k| &k.fingerprint == print)
            .nth(1)
            .is_some()
    }
}

/// Show Its Copies, in a file's menu: only `file`'s copies shown.
pub(super) fn menu(ui: &mut egui::Ui, clipart: &mut Clipart, files: &[PathBuf]) {
    let one = match files {
        [one] if clipart.has_copies(one) => Some(one),
        _ => None,
    };
    if ui
        .add_enabled(
            one.is_some(),
            egui::Button::new(tr!("clipart-show-its-copies")),
        )
        .on_hover_hint(tr!("clipart-show-its-copies-hint"))
        .clicked()
        && let Some(one) = one
    {
        clipart.show = Show::Duplicates;
        clipart.copies_of = Some(one.clone());
        ui.close();
    }
}

/// Above the tiles while copies are shown: whose copies, and a way back to all of them;
/// a spinner while files are read to be sure.
pub(super) fn heading(ui: &mut egui::Ui, clipart: &mut Clipart, busy: bool) {
    if let Some(of) = &clipart.copies_of {
        let name = super::name(of);
        ui.horizontal(|ui| {
            ui.label(tr!("clipart-copies-of", name = name));
            if ui.small_button(tr!("clipart-all-copies")).clicked() {
                clipart.copies_of = None;
            }
        });
    }
    if busy {
        ui.horizontal(|ui| {
            ui.spinner();
            ui.weak(tr!("clipart-copies-reading"));
        });
    }
}
