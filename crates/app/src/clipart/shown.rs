//! Which of the files where the Library looks are shown: the Show filter, the search (by
//! meaning too, with the ADV-Lib and Tag add-on), and variants folded into one tile.

use super::{Clipart, Entry, Show, search, variants};
use eframe::egui;
use std::collections::HashMap;
use std::path::PathBuf;

impl Clipart {
    /// Of `here`, the files shown, in order; how many variants each tile standing for
    /// several stands for; and whether copies are still being read to be sure.
    pub(super) fn shown<'a>(
        &mut self,
        ctx: &egui::Context,
        here: &[&'a Entry],
    ) -> (Vec<&'a Entry>, HashMap<PathBuf, usize>, bool) {
        let (copies, busy) = if self.show == Show::Duplicates {
            self.copies(ctx, here)
        } else {
            (HashMap::new(), false)
        };
        self.measure(here);
        self.recognise(ctx, here);
        let words = search::words(&self.search);
        let (mut shown, rest): (Vec<&Entry>, Vec<&Entry>) = (here.iter().copied())
            .filter(|e| match self.show {
                Show::Everything => true,
                Show::Only(kind) => !e.missing && self.kind(e) == kind,
                Show::Missing => e.missing,
                Show::Damaged => self.index.damage(&e.file).is_some(),
                Show::Favourites => self.index.is_favourite(&e.file),
                Show::Duplicates => copies.contains_key(&e.file),
            })
            .filter(|e| self.shaped(e))
            .partition(|e| self.searched_for(&e.file, &words));
        // then those whose pictures look like what was searched for (with ADV-Lib and Tag)
        if !words.is_empty() {
            shown.extend(self.looking_like(rest));
        }
        if self.show == Show::Duplicates {
            // copies side by side, each one's set kept together
            shown.sort_by_key(|e| copies.get(&e.file));
            return (shown, HashMap::new(), busy);
        }
        let (shown, counts) = variants::group(shown, &self.opened);
        (shown, counts, busy)
    }
}
