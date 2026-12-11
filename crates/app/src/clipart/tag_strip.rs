//! The tag strip: one row above the tiles, always there and always one row high (so picking
//! a file never moves the tiles under the pointer), scrolling sideways when long. With files
//! picked, their tags: a tag all of them have is shown plainly; one only some have is shown
//! faintly with how many, and clicking it gives it to the rest. × takes a tag off all of
//! them, and + adds a new one to all of them.

use super::{Clipart, index::Index};
use eframe::egui;
use powerwhittle_bug_report::hint::HoverHint as _;
use powerwhittle_i18n::tr;
use std::collections::BTreeMap;
use std::path::PathBuf;

/// Each tag any of `files` has, and how many of them have it, in order.
pub(super) fn counted(index: &Index, files: &[PathBuf]) -> BTreeMap<String, usize> {
    let mut counts = BTreeMap::new();
    for file in files {
        for tag in index.tags_of(file) {
            *counts.entry(tag.to_owned()).or_insert(0) += 1;
        }
    }
    counts
}

/// What a click on the strip asks for.
enum Asked {
    /// Give this tag to every file picked.
    ToAll(String),
    /// Take this tag off every file picked.
    Off(String),
    /// Open Add Tag for the files picked.
    New,
    /// Pick none.
    Clear,
}

/// The strip, for the files picked; with none, a word on what it is for.
pub(super) fn strip(ui: &mut egui::Ui, clipart: &mut Clipart) {
    let files = clipart.selected.clone();
    let counts = counted(&clipart.index, &files);
    let mut asked = None;
    let height = ui.spacing().interact_size.y;
    let row = |ui: &mut egui::Ui| {
        ui.set_min_height(height);
        if files.len() > 1 {
            ui.label(tr!("clipart-picked", count = files.len()));
            if ui.small_button(tr!("clipart-clear")).clicked() {
                asked = Some(Asked::Clear);
            }
        }
        ui.weak(tr!("clipart-tag-strip-tags"));
        if files.is_empty() {
            ui.weak(tr!("clipart-tag-strip-pick"));
            return;
        }
        if counts.is_empty() {
            ui.weak(tr!("clipart-tag-strip-none"));
        }
        for (tag, &count) in &counts {
            let all = count == files.len();
            let text = if all {
                egui::RichText::new(tag)
            } else {
                egui::RichText::new(format!("{tag} {count}/{}", files.len())).weak()
            };
            let chip = ui.add(egui::Button::new(text.small()).corner_radius(8.0));
            let chip = if all {
                chip
            } else {
                chip.on_hover_hint(tr!("clipart-tag-strip-some-hint", count = count))
            };
            if chip.clicked() && !all {
                asked = Some(Asked::ToAll(tag.clone()));
            }
            if ui
                .small_button("×")
                .on_hover_hint(tr!("clipart-tag-strip-remove-hint", tag = tag.as_str()))
                .clicked()
            {
                asked = Some(Asked::Off(tag.clone()));
            }
        }
        if clipart.tagging.is_none()
            && ui
                .small_button("+")
                .on_hover_hint(tr!("clipart-tag-strip-add-hint"))
                .clicked()
        {
            asked = Some(Asked::New);
        }
    };
    egui::ScrollArea::horizontal()
        .id_salt("library_tag_strip")
        .auto_shrink([false, true])
        .show(ui, |ui| ui.horizontal(row));
    let done = match asked {
        Some(Asked::ToAll(tag)) => clipart.index.add_tag(&files, &tag),
        Some(Asked::Off(tag)) => clipart.index.remove_tag(&files, &tag),
        Some(Asked::New) => {
            clipart.tagging = Some((files, String::new()));
            Ok(())
        }
        Some(Asked::Clear) => {
            clipart.selected.clear();
            Ok(())
        }
        None => Ok(()),
    };
    if let Err(e) = done {
        clipart.trouble = Some(e);
    }
}
