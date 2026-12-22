//! Import Model Pack: a zip of models (a set archive, with or without a manifest) copied
//! into a library folder, where it shows as a category of its own. The zip is checked
//! first (it must open and hold at least one model), copied in the background with its
//! progress shown (a pack can be 100 MB, onto a network share), never moved or unzipped;
//! then the Library opens its category. A pack already in the library is offered instead
//! of a second copy.

use super::index::fingerprint;
use super::{Clipart, Importable, Picked, archive, name};
use eframe::egui;
use powerwhittle_bug_report::hint::HoverHint as _;
use powerwhittle_i18n::tr;
use std::io::{Read as _, Write as _};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::mpsc;

/// What the check found in a pack, before it is copied.
#[derive(Clone, Debug, PartialEq)]
pub struct Checked {
    /// Its set's name: the manifest's, else the zip's.
    pub name: String,
    /// How many models (tiles) it holds.
    pub models: usize,
    /// Whether it has a manifest the Library reads.
    pub manifest: bool,
    /// Its size on disk, in bytes.
    pub bytes: u64,
    /// Where the same pack (by its contents) already is in the library, if it is.
    pub already: Option<PathBuf>,
}

/// Checks the pack at `zip`: that it opens and holds at least one model something in
/// `importable` imports (paths out of the zip and huge files are left out, as in the
/// Library); and whether one of `known` (the set archives in the library) is the same pack.
pub fn check(zip: &Path, importable: &Importable, known: &[PathBuf]) -> Result<Checked, String> {
    let said = |why: String| tr!("clipart-pack-could-not-read", name = name(zip), error = why);
    let bytes = std::fs::metadata(zip)
        .map_err(|e| said(e.to_string()))?
        .len();
    let set = archive::read(zip, importable).map_err(said)?;
    if set.tiles.is_empty() {
        return Err(tr!("clipart-pack-no-models", name = name(zip)));
    }
    Ok(Checked {
        name: set.name,
        models: set.tiles.len(),
        manifest: set.manifest,
        bytes,
        already: same_as(zip, bytes, known),
    })
}

/// Which of `known` has the same contents as `zip` (`bytes` long): only those of its size
/// are read.
fn same_as(zip: &Path, bytes: u64, known: &[PathBuf]) -> Option<PathBuf> {
    let sized = |k: &&PathBuf| std::fs::metadata(k).is_ok_and(|m| m.len() == bytes);
    let mut sized = known.iter().filter(sized).peekable();
    sized.peek()?;
    let print = fingerprint::of(zip).ok()?;
    sized
        .find(|k| fingerprint::of(k).is_ok_and(|p| p == print))
        .cloned()
}

/// Where a pack named `file` goes in `folder`: its own name, else the first of
/// `Name (2).zip`, `Name (3).zip`... that isn't taken.
pub fn free_name(folder: &Path, file: &str) -> PathBuf {
    let at = folder.join(file);
    if !at.exists() {
        return at;
    }
    let path = Path::new(file);
    let stem = path
        .file_stem()
        .map_or_else(String::new, |s| s.to_string_lossy().into_owned());
    let extension = path
        .extension()
        .map_or_else(String::new, |e| format!(".{}", e.to_string_lossy()));
    (2..10_000)
        .map(|n| folder.join(format!("{stem} ({n}){extension}")))
        .find(|p| !p.exists())
        .unwrap_or(at)
}

/// Copies `from` to `to`, counting the bytes copied in `done`, through a `.part` file beside
/// `to` so a copy cut short never looks like a pack. Stops (and tidies up) when `cancel`
/// is set. `from` is only read.
pub fn copy(from: &Path, to: &Path, done: &AtomicU64, cancel: &AtomicBool) -> std::io::Result<()> {
    let part = to.with_extension("zip.part");
    let copied = (|| {
        let mut reading = std::fs::File::open(from)?;
        let mut writing = std::fs::File::create(&part)?;
        let mut buffer = vec![0; 1 << 20];
        loop {
            if cancel.load(Ordering::Relaxed) {
                return Err(std::io::Error::new(
                    std::io::ErrorKind::Interrupted,
                    tr!("clipart-pack-cancelled"),
                ));
            }
            let n = reading.read(&mut buffer)?;
            if n == 0 {
                break;
            }
            writing.write_all(&buffer[..n])?;
            done.fetch_add(n as u64, Ordering::Relaxed);
        }
        writing.sync_all()?;
        drop(writing);
        std::fs::rename(&part, to)
    })();
    if copied.is_err() {
        let _ = std::fs::remove_file(&part);
    }
    copied
}

/// The folder a pack is copied into unless another is picked: `last` (the one used last
/// time) while it is in the library, else the first library folder.
pub fn default_target(folders: &[PathBuf], last: Option<&Path>) -> Option<PathBuf> {
    last.filter(|l| folders.iter().any(|f| l.starts_with(f)) && l.is_dir())
        .map(Path::to_path_buf)
        .or_else(|| folders.first().cloned())
}

/// Where the folder last copied into is kept, beside the library's folders kept at `store`.
fn last_path(store: &Path) -> PathBuf {
    store.with_file_name("library-import-to.json")
}

/// A copy under way: how far, how big, its stop, and how it ended.
struct Copying {
    done: Arc<AtomicU64>,
    total: u64,
    cancel: Arc<AtomicBool>,
    ended: mpsc::Receiver<Result<PathBuf, String>>,
}

/// Where an import is.
enum Stage {
    Checking(mpsc::Receiver<Result<Checked, String>>),
    Ready(Checked),
    Copying(Copying),
    Failed(String),
}

/// An import under way: the zip, the folder it goes into, and where it is.
pub(super) struct Importing {
    zip: PathBuf,
    to: Option<PathBuf>,
    stage: Stage,
}

impl Clipart {
    /// Import Model Pack: checks `zip` in the background, to copy into `to` (the folder
    /// last used, or the first library folder, when `None`) once confirmed.
    pub fn import_pack(&mut self, zip: PathBuf, to: Option<PathBuf>, ctx: Option<&egui::Context>) {
        log::info!("Import Model Pack: {}", zip.display());
        self.large_open = true;
        let last = (self.store.as_deref())
            .and_then(|s| std::fs::read(last_path(s)).ok())
            .and_then(|b| serde_json::from_slice::<PathBuf>(&b).ok());
        let to = to.or_else(|| default_target(&self.folders, last.as_deref()));
        let known: Vec<PathBuf> =
            (self.listing.as_ref()).map_or_default(|(_, _, l)| l.sets.keys().cloned().collect());
        let importable = self.kinds.clone();
        let (send, receive) = mpsc::channel();
        let (asked, ctx) = (zip.clone(), ctx.cloned());
        let stage = match powerwhittle_core::work::background("library pack check", move || {
            powerwhittle_priority::lower_this_thread();
            let _ = send.send(check(&asked, &importable, &known));
            if let Some(ctx) = ctx {
                ctx.request_repaint();
            }
        }) {
            Ok(_) => Stage::Checking(receive),
            Err(e) => Stage::Failed(e.to_string()),
        };
        self.importing = Some(Importing { zip, to, stage });
    }

    /// Import Model Pack's folder, as picked with Another Folder….
    pub fn import_pack_into(&mut self, folder: PathBuf) {
        if let Some(importing) = &mut self.importing {
            importing.to = Some(folder);
        }
    }

    /// Starts copying the pack checked, in the background.
    fn start_copy(&mut self, ctx: &egui::Context) {
        let Some(importing) = &mut self.importing else {
            return;
        };
        let (Some(folder), Stage::Ready(checked)) = (&importing.to, &importing.stage) else {
            return;
        };
        let to = free_name(folder, &name(&importing.zip));
        let (done, cancel) = (
            Arc::new(AtomicU64::new(0)),
            Arc::new(AtomicBool::new(false)),
        );
        let (send, ended) = mpsc::channel();
        let total = checked.bytes;
        let (from, counting, stop, ctx) = (
            importing.zip.clone(),
            done.clone(),
            cancel.clone(),
            ctx.clone(),
        );
        let started = powerwhittle_core::work::background("library pack copy", move || {
            let began = std::time::Instant::now();
            let copied = std::fs::create_dir_all(to.parent().unwrap_or(Path::new(".")))
                .and_then(|()| copy(&from, &to, &counting, &stop));
            match &copied {
                Ok(()) => log::info!(
                    "Copied model pack {} to {} in {:?}",
                    from.display(),
                    to.display(),
                    began.elapsed()
                ),
                Err(e) => log::error!("Couldn't copy model pack {}: {e}", from.display()),
            }
            let said = copied.map(|()| to.clone()).map_err(|e| {
                tr!(
                    "clipart-pack-could-not-copy",
                    name = name(&from),
                    error = e.to_string()
                )
            });
            let _ = send.send(said);
            ctx.request_repaint();
        });
        importing.stage = match started {
            Ok(_) => Stage::Copying(Copying {
                done,
                total,
                cancel,
                ended,
            }),
            Err(e) => Stage::Failed(e.to_string()),
        };
    }

    /// Takes in a check or copy finished since: a pack copied is added (its folder too, if
    /// it isn't in the library yet), and its category opened.
    fn follow_import(&mut self) {
        let Some(importing) = &mut self.importing else {
            return;
        };
        let stopped = || Stage::Failed(tr!("clipart-pack-stopped"));
        let next = match &importing.stage {
            Stage::Checking(rx) => match rx.try_recv() {
                Ok(Ok(checked)) => Stage::Ready(checked),
                Ok(Err(e)) => Stage::Failed(e),
                Err(mpsc::TryRecvError::Empty) => return,
                Err(mpsc::TryRecvError::Disconnected) => stopped(),
            },
            Stage::Copying(copying) => match copying.ended.try_recv() {
                Ok(Ok(pack)) => return self.imported(pack),
                Ok(Err(e)) => Stage::Failed(e),
                Err(mpsc::TryRecvError::Empty) => return,
                Err(mpsc::TryRecvError::Disconnected) => stopped(),
            },
            Stage::Ready(_) | Stage::Failed(_) => return,
        };
        importing.stage = next;
    }

    /// `pack` copied: its folder kept for next time (and added to the library if it isn't
    /// in it), and its category looked in.
    fn imported(&mut self, pack: PathBuf) {
        self.importing = None;
        let Some(folder) = pack.parent().map(Path::to_path_buf) else {
            return;
        };
        if let Some(store) = &self.store
            && let Ok(bytes) = serde_json::to_vec(&folder)
        {
            // only a convenience: the first library folder is offered next time
            let _ = powerwhittle_core::file::write_atomic(&last_path(store), &bytes);
        }
        if !self.folders.iter().any(|f| folder.starts_with(f))
            && let Err(e) = self.add(folder)
        {
            self.trouble = Some(e);
        }
        self.again = true;
        self.choose(Some(pack));
    }

    /// Waits for the import's check or copy (for tests).
    #[cfg(test)]
    pub(super) fn wait_import(&mut self) {
        let started = std::time::Instant::now();
        while started.elapsed() < std::time::Duration::from_secs(10) {
            self.follow_import();
            match self.importing.as_ref().map(|i| &i.stage) {
                Some(Stage::Checking(_) | Stage::Copying(_)) => {
                    std::thread::sleep(std::time::Duration::from_millis(5));
                }
                _ => return,
            }
        }
    }

    /// What the check found, while it waits to be confirmed (for tests).
    #[cfg(test)]
    pub(super) fn import_checked(&self) -> Option<Result<&Checked, &str>> {
        match &self.importing.as_ref()?.stage {
            Stage::Ready(c) => Some(Ok(c)),
            Stage::Failed(e) => Some(Err(e)),
            _ => None,
        }
    }

    /// Confirms the import, as its Import button does (for tests).
    #[cfg(test)]
    pub(super) fn confirm_import(&mut self) {
        self.start_copy(&egui::Context::default());
    }
}

/// Import Model Pack's window, while there is an import: its check, the folder to copy
/// into, and its copy's progress. Asks for another folder when Another Folder… is pressed.
pub(super) fn window(ctx: &egui::Context, clipart: &mut Clipart) -> Option<Picked> {
    clipart.follow_import();
    let importing = clipart.importing.as_ref()?;
    let mut picked = None;
    let mut act = None;
    let title = tr!("clipart-pack-title", file = name(&importing.zip));
    egui::Window::new(title)
        .id(egui::Id::unique("library_import_pack"))
        .collapsible(false)
        .resizable(false)
        .default_width(420.0)
        .show(ctx, |ui| {
            act = body(ui, clipart, &mut picked);
        });
    match act {
        Some(Act::Copy) => clipart.start_copy(ctx),
        Some(Act::Show(pack)) => {
            clipart.importing = None;
            clipart.choose(Some(pack));
        }
        Some(Act::Close) => {
            if let Some(Stage::Copying(c)) = clipart.importing.as_ref().map(|i| &i.stage) {
                c.cancel.store(true, Ordering::Relaxed);
            } else {
                clipart.importing = None;
            }
        }
        None => {}
    }
    if clipart
        .importing
        .as_ref()
        .is_some_and(|i| matches!(i.stage, Stage::Checking(_) | Stage::Copying(_)))
    {
        ctx.request_repaint_after(std::time::Duration::from_millis(100));
    }
    picked
}

/// What the window's buttons asked for.
enum Act {
    Copy,
    Show(PathBuf),
    Close,
}

/// The window's insides, for the stage the import is at.
fn body(ui: &mut egui::Ui, clipart: &mut Clipart, picked: &mut Option<Picked>) -> Option<Act> {
    let folders = clipart.folders.clone();
    let importing = clipart.importing.as_mut()?;
    match &importing.stage {
        Stage::Checking(_) => {
            ui.horizontal(|ui| {
                ui.spinner();
                ui.label(tr!("clipart-pack-checking"));
            });
            ui.button(tr!("clipart-cancel"))
                .clicked()
                .then_some(Act::Close)
        }
        Stage::Failed(why) => {
            ui.colored_label(ui.visuals().error_fg_color, why);
            ui.button(tr!("clipart-pack-close"))
                .clicked()
                .then_some(Act::Close)
        }
        Stage::Copying(c) => {
            let done = c.done.load(Ordering::Relaxed);
            #[expect(clippy::cast_precision_loss, reason = "a fraction for a progress bar")]
            let fraction = if c.total == 0 {
                0.0
            } else {
                done as f32 / c.total as f32
            };
            ui.label(tr!("clipart-pack-copying"));
            ui.add(egui::ProgressBar::new(fraction.min(1.0)).show_percentage());
            let cancelling = c.cancel.load(Ordering::Relaxed);
            ui.add_enabled(!cancelling, egui::Button::new(tr!("clipart-cancel")))
                .clicked()
                .then_some(Act::Close)
        }
        Stage::Ready(checked) => {
            let checked = checked.clone();
            ready(ui, &checked, &folders, &mut importing.to, picked)
        }
    }
}

/// The check's findings, the folder to copy into, and Import.
fn ready(
    ui: &mut egui::Ui,
    checked: &Checked,
    folders: &[PathBuf],
    to: &mut Option<PathBuf>,
    picked: &mut Option<Picked>,
) -> Option<Act> {
    let mut act = None;
    ui.heading(&checked.name);
    ui.label(tr!(
        "clipart-pack-holds",
        count = checked.models,
        size = super::properties::file_size(checked.bytes)
    ));
    ui.weak(if checked.manifest {
        tr!("clipart-pack-with-manifest")
    } else {
        tr!("clipart-pack-without-manifest")
    });
    if let Some(already) = &checked.already {
        ui.colored_label(
            ui.visuals().warn_fg_color,
            tr!(
                "clipart-pack-already",
                place = already.display().to_string()
            ),
        );
        if ui.button(tr!("clipart-pack-show-it")).clicked() {
            act = Some(Act::Show(already.clone()));
        }
    }
    ui.add_space(6.0);
    ui.horizontal(|ui| {
        ui.label(tr!("clipart-pack-copy-to"));
        let shown = to
            .as_deref()
            .map_or_else(|| tr!("clipart-pack-no-folder"), name);
        egui::ComboBox::from_id_salt("library_pack_folder")
            .selected_text(shown)
            .show_ui(ui, |ui| {
                for folder in folders {
                    ui.selectable_value(to, Some(folder.clone()), name(folder))
                        .on_hover_hint(folder.display().to_string());
                }
            });
        if ui
            .button(tr!("clipart-pack-another-folder"))
            .on_hover_hint(tr!("clipart-pack-another-folder.tooltip"))
            .clicked()
        {
            *picked = Some(Picked::PackFolder);
        }
    });
    if let Some(folder) = to.as_deref() {
        ui.weak(folder.display().to_string());
    }
    ui.add_space(6.0);
    ui.horizontal(|ui| {
        let words = if checked.already.is_some() {
            tr!("clipart-pack-copy-anyway")
        } else {
            tr!("clipart-pack-import")
        };
        if ui
            .add_enabled(to.is_some(), egui::Button::new(words))
            .on_hover_hint(tr!("clipart-pack-import.tooltip"))
            .on_disabled_hover_text(tr!("clipart-pack-pick-a-folder"))
            .clicked()
        {
            act = Some(Act::Copy);
        }
        if ui.button(tr!("clipart-cancel")).clicked() {
            act = Some(Act::Close);
        }
    });
    act
}

#[cfg(test)]
mod tests;
