//! Shape and size in the Library: ticks for Wide, Tall and Square (from each file's size as
//! its preview shows it), and Fits my material, for models that fit the open job's
//! material when scaled evenly to its width and length. Files not measured yet are
//! measured in the background, as their previews are made. The ticks, and whether the
//! first-open tip was seen, are remembered on this computer.

use super::{Clipart, Entry, Kind, preview};
use eframe::egui;
use powerwhittle_bug_report::hint::HoverHint as _;
use powerwhittle_i18n::tr;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

/// How much longer than it is high a wide file is (and the other way, a tall one).
const LONGER: f64 = 1.25;

/// The Library's ticks and tip, kept between runs.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
#[expect(clippy::struct_excessive_bools, reason = "ticks, each on or off")]
pub struct View {
    pub wide: bool,
    pub tall: bool,
    pub square: bool,
    pub fits: bool,
    /// The first-open tip was closed.
    pub tip_seen: bool,
    /// The thumbnails' edge, in rows, as Ctrl+wheel left it; `None`: the usual size.
    pub thumbnail: Option<f32>,
    /// Folders of My Folders made here and not filled yet (a filled one is kept with its
    /// files, in the sidecar).
    pub made_folders: std::collections::BTreeSet<String>,
    /// Where tags were put in the tag tree here, beyond the places PowerWhittle knows.
    pub genus: super::genus::Placed,
}

impl View {
    /// As kept beside the Library's folders at `store`.
    pub fn load(store: Option<&Path>) -> Self {
        (store.map(view_path))
            .and_then(|p| std::fs::read(p).ok())
            .and_then(|b| serde_json::from_slice(&b).ok())
            .unwrap_or_default()
    }

    pub(super) fn save(&self, store: Option<&Path>) {
        if let Some(path) = store.map(view_path)
            && let Ok(bytes) = serde_json::to_vec_pretty(self)
        {
            // only a convenience: lost, the ticks start clear next time
            let _ = powerwhittle_core::file::write_atomic(&path, &bytes);
        }
    }

    /// Whether any shape is ticked.
    fn shaped(&self) -> bool {
        self.wide || self.tall || self.square
    }
}

fn view_path(store: &Path) -> PathBuf {
    store.with_file_name("library-view.json")
}

/// Whether a file `size` across and up is wide (`Some(true)`), tall (`Some(false)`) or
/// square (`None`).
fn wide(size: [f32; 3]) -> Option<bool> {
    let [w, h, _] = size.map(f64::from);
    if w >= h * LONGER {
        Some(true)
    } else if h >= w * LONGER {
        Some(false)
    } else {
        None
    }
}

/// Whether a model of `size` (across, up, deep), scaled evenly to fit within `material`'s
/// width and length (either way round), is no deeper than its thickness. A picture or flat
/// drawing (no depth) always fits.
fn fits(size: [f32; 3], material: [f64; 3]) -> bool {
    let [w, h, d] = size.map(f64::from);
    let [width, length, thickness] = material;
    if d <= 0.0 {
        return true;
    }
    if w <= 0.0 || h <= 0.0 {
        return false;
    }
    let scale = (width / w).min(length / h).max((width / h).min(length / w));
    d * scale <= thickness + 1e-9
}

impl Clipart {
    /// Whether `entry` passes the shape ticks and Fits my material. Files not measured yet
    /// pass, until they are.
    pub(super) fn shaped(&self, entry: &Entry) -> bool {
        let Some(size) = self.index.size_of(&entry.file) else {
            return true;
        };
        let view = &self.view;
        let shape = !view.shaped()
            || match wide(size) {
                Some(true) => view.wide,
                Some(false) => view.tall,
                None => view.square,
            };
        let material = match (view.fits, self.material) {
            (true, Some(material)) if self.kind(entry) == Kind::Model => fits(size, material),
            _ => true,
        };
        shape && material
    }

    /// Takes in the sizes found as previews were made and as files were measured; while a
    /// tick needs them, asks for the files of `here` not measured yet to be measured, on a
    /// few threads of their own (see [`super::measuring`]), so the tiles on screen come first.
    pub(super) fn measure(&mut self, here: &[&Entry]) {
        let found = (self.previews.measured().into_iter())
            .chain(self.large.measured())
            .chain(self.measuring.take());
        for (file, size) in found.collect::<Vec<_>>() {
            self.index.set_size(&file, size);
        }
        if !(self.view.shaped() || self.view.fits) {
            return;
        }
        for entry in here {
            let extension = preview::extension(&entry.file);
            let picture = super::BITMAPS.contains(&extension.as_str()) && entry.picture.is_none();
            let model = preview::MODELS.contains(&extension.as_str())
                || preview::DRAWINGS.contains(&extension.as_str());
            // kept by its contents: not until it is known by them
            if entry.missing
                || !(model || picture)
                || self.index.size_of(&entry.file).is_some()
                || self.index.fingerprint_of(&entry.file).is_none()
            {
                continue;
            }
            // a model with a picture beside it is measured from the model
            let turn = self.index.turn_of(&entry.file);
            self.measuring.ask(&entry.file, model, turn);
        }
    }
}

/// The shape ticks and Fits my material, under the search box.
pub(super) fn ticks(ui: &mut egui::Ui, clipart: &mut Clipart) {
    let before = clipart.view.clone();
    ui.horizontal_wrapped(|ui| {
        let view = &mut clipart.view;
        ui.checkbox(&mut view.wide, tr!("clipart-wide"))
            .on_hover_hint(tr!("clipart-wide-hint"));
        ui.checkbox(&mut view.tall, tr!("clipart-tall"))
            .on_hover_hint(tr!("clipart-tall-hint"));
        ui.checkbox(&mut view.square, tr!("clipart-square"))
            .on_hover_hint(tr!("clipart-square-hint"));
        let job = clipart.material.is_some();
        ui.add_enabled(
            job,
            egui::Checkbox::new(&mut view.fits, tr!("clipart-fits")),
        )
        .on_hover_hint(tr!("clipart-fits-hint"))
        .on_disabled_hover_text(tr!("clipart-fits-no-job"));
        // the first time, a big library takes a while to measure: say so, and show it fill in
        let left = clipart.measuring.left();
        if left > 0 && (clipart.view.shaped() || clipart.view.fits) {
            ui.spinner();
            ui.weak(tr!("clipart-measuring", count = left))
                .on_hover_hint(tr!("clipart-measuring-hint"));
            ui.ctx()
                .request_repaint_after(std::time::Duration::from_millis(250));
        }
    });
    if clipart.view != before {
        clipart.view.save(clipart.store.as_deref());
    }
}

/// The first time the Library is opened, a line pointing at search, the star and tags.
pub(super) fn tip(ui: &mut egui::Ui, clipart: &mut Clipart) {
    if clipart.view.tip_seen {
        return;
    }
    ui.horizontal_wrapped(|ui| {
        ui.weak(tr!("clipart-first-tip"));
        if ui.small_button(tr!("clipart-got-it")).clicked() {
            clipart.view.tip_seen = true;
            clipart.view.save(clipart.store.as_deref());
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shapes() {
        assert_eq!(wide([30.0, 20.0, 1.0]), Some(true));
        assert_eq!(wide([20.0, 30.0, 1.0]), Some(false));
        assert_eq!(wide([22.0, 20.0, 1.0]), None);
    }

    /// Scaled evenly to the material's width and length, either way round, no deeper
    /// than it is thick.
    #[test]
    fn fitting_the_material() {
        let board = [300.0, 200.0, 19.0];
        // 100 x 100 x 10: scaled 2x to 200 square, 20 deep: too deep
        assert!(!fits([100.0, 100.0, 10.0], board));
        assert!(fits([100.0, 100.0, 9.0], board));
        // 100 x 150 turned to 150 x 100: 2x, so 9 deep becomes 18
        assert!(fits([100.0, 150.0, 9.0], board));
        assert!(fits([4000.0, 3000.0, 0.0], board), "a picture always fits");
    }

    #[test]
    fn remembered() {
        let dir = std::env::temp_dir().join(format!("pw-view-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let store = dir.join("library-folders.json");
        let view = View {
            wide: true,
            fits: true,
            tip_seen: true,
            thumbnail: Some(6.5),
            ..View::default()
        };
        view.save(Some(&store));
        assert_eq!(View::load(Some(&store)), view);
        assert_eq!(View::load(None), View::default());
        std::fs::remove_dir_all(dir).unwrap();
    }
}
