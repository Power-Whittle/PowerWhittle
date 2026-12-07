//! The ADV-Lib and Tag add-on, seen from the Library. When it is installed, the Library
//! gains three operations: Auto Tag (each file's picture is looked at once, in the
//! background, and what it shows is suggested as tags), Retag (look again), and search by
//! meaning (files whose pictures look like the words searched are shown after those whose
//! names or tags match, marked "looks like"). Without it, none of these show and nothing
//! else changes.
//!
//! The add-on's program runs in its own process, started when first needed and kept while
//! PowerWhittle runs. It is sent one request a line (`picture <file>`, `text <words>`) and
//! answers each with one JSON line; this module's one thread does nothing but wait on it.
//! Tagging follows the whole Library once a frame whether the Library is shown or not
//! ([`Clipart::follow_tagging`]): every picture still to look at is handed over at once, and
//! the thread works through them with no frames needed (a minimised window draws none),
//! answering a search first.

mod vectors;

use super::index::Fingerprint;
use super::{Clipart, Entry, preview, search};
use eframe::egui;
use powerwhittle_bug_report::hint::HoverHint as _;
use powerwhittle_i18n::tr;
use serde::Deserialize;
use std::collections::{BTreeSet, HashSet, VecDeque};
use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Receiver, Sender, TryRecvError, channel};
use std::time::{Duration, Instant};
pub use vectors::Vectors;

/// The add-on's id: its folder under the add-ons folder.
pub const ADDON_ID: &str = "adv-lib-tag";

/// How often the Library is gone through for pictures still to look at.
const SCAN_EVERY: Duration = Duration::from_secs(1);
/// How often to look again for the add-on, when it isn't installed.
const LOOK_EVERY: Duration = Duration::from_secs(10);
/// How long after the program stopped to try starting it again.
const RETRY: Duration = Duration::from_secs(300);

static FROM_PICTURES: AtomicBool = AtomicBool::new(true);

/// Options ▸ Library ▸ Suggest tags from pictures, as set (from Options).
pub fn set_from_pictures(on: bool) {
    FROM_PICTURES.store(on, Ordering::Relaxed);
}

/// Whether tags are suggested from pictures (when the add-on is installed).
pub fn from_pictures() -> bool {
    FROM_PICTURES.load(Ordering::Relaxed)
}

/// The add-on's program file name on this system.
pub fn program_name() -> String {
    format!("powerwhittle-adv-lib-tag{}", std::env::consts::EXE_SUFFIX)
}

/// The installed add-on's program in `addons` (the add-ons folder), if it is there and
/// official: the Library runs it without asking, so only one signed with PowerWhittle's
/// release key.
pub fn find(addons: &Path) -> Option<PathBuf> {
    let program = addons.join(ADDON_ID).join(program_name());
    let signed = powerwhittle_updater::addon::installed(addons, ADDON_ID).is_some_and(|r| r.signed);
    (signed && program.is_file()).then_some(program)
}

/// What the program says once its model is loaded.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq)]
pub struct Ready {
    /// The picture size it reads best.
    pub picture_size: u32,
    /// With `bias`, turns a closeness between vectors into how likely a match is.
    pub scale: f32,
    pub bias: f32,
    /// How likely a match must be.
    pub threshold: f32,
}

impl Ready {
    /// How likely (0 to 1) the text whose vector is `text` describes the picture whose
    /// vector is `picture` (both of length 1).
    pub fn likelihood(&self, text: &[f32], picture: &[f32]) -> f32 {
        let closeness: f32 = text.iter().zip(picture).map(|(a, b)| a * b).sum();
        1.0 / (1.0 + (-(closeness * self.scale + self.bias)).exp())
    }
}

/// One answer from the program.
#[derive(Debug, Default, Deserialize)]
struct Answer {
    #[serde(default)]
    vector: Vec<f32>,
    #[serde(default)]
    tags: Vec<Tag>,
    error: Option<String>,
}

#[derive(Debug, Deserialize)]
struct Tag {
    tag: String,
}

/// A picture to look at: the file, its contents, and how to find its preview.
struct Look {
    file: PathBuf,
    fingerprint: Fingerprint,
    picture: Option<PathBuf>,
    stamp: u64,
    how: preview::How,
}

enum Job {
    Picture(Look),
    Text(String),
}

enum Done {
    Ready(Ready),
    Picture(Look, Result<(Vec<f32>, BTreeSet<String>), String>),
    Text(String, Result<Vec<f32>, String>),
    Stopped(String),
}

/// The program, running.
struct Worker {
    send: Sender<Job>,
    done: Receiver<Done>,
}

/// What the Library knows of the add-on and asked of it.
#[derive(Default)]
pub struct Recognition {
    /// The add-on's program, once found; when it was last looked for.
    program: Option<PathBuf>,
    looked: Option<Instant>,
    /// Where the program may keep what it works out once (its word vectors).
    keep: Option<PathBuf>,
    /// Where the Library keeps previews: the pictures sent are kept there.
    previews: Option<PathBuf>,
    worker: Option<Worker>,
    ready: Option<Ready>,
    /// The files whose pictures were sent and not yet answered, by their contents.
    asked: HashSet<Fingerprint>,
    /// The files whose pictures it couldn't look at, by their contents: not sent again
    /// every scan (a changed file is new contents, and is), only on Retag.
    failed: HashSet<Fingerprint>,
    /// When the program last stopped, and why: it isn't started again until [`RETRY`].
    stopped: Option<(Instant, String)>,
    /// Each file's picture vector, by its contents.
    pub vectors: Vectors,
    /// The search the vector below is for, and that vector once it's in.
    query: Option<(String, Option<Vec<f32>>)>,
    /// The files shown because their pictures look like the search.
    pub looks_like: HashSet<PathBuf>,
    /// When the Library was last gone through for pictures to look at, and how many it
    /// has to look at in all.
    scanned: Option<Instant>,
    pictures: usize,
}

impl Recognition {
    /// Recognition with the add-on in the add-ons folder, picture vectors kept at
    /// `vectors`, and the program's own working files in `keep`.
    pub fn load(vectors: Option<PathBuf>, keep: Option<PathBuf>) -> Self {
        Self {
            vectors: Vectors::load(vectors),
            keep,
            previews: crate::files::clipart_previews_path(),
            ..Self::default()
        }
    }

    /// Recognition with the program at `program`, previews kept in `previews` (tests).
    #[cfg(all(test, unix))]
    pub fn with_program(program: PathBuf, previews: PathBuf) -> Self {
        Self {
            program: Some(program),
            looked: Some(Instant::now()),
            previews: Some(previews),
            ..Self::default()
        }
    }

    /// Whether the add-on is installed (looked for now and then).
    pub fn installed(&mut self) -> bool {
        if self.program.is_none() && self.looked.is_none_or(|t| t.elapsed() >= LOOK_EVERY) {
            self.looked = Some(Instant::now());
            self.program = crate::depth::addons_dir().and_then(|d| find(&d));
        }
        self.program.is_some()
    }

    /// Sends `job`, starting the program first if it isn't running.
    fn send(&mut self, job: Job) -> bool {
        if self.worker.is_none() {
            if self
                .stopped
                .as_ref()
                .is_some_and(|(t, _)| t.elapsed() < RETRY)
            {
                return false;
            }
            let Some(program) = self.program.clone() else {
                return false;
            };
            self.worker = Some(start(program, self.keep.clone(), self.previews.clone()));
        }
        let sent = self
            .worker
            .as_ref()
            .is_some_and(|w| w.send.send(job).is_ok());
        if !sent {
            self.worker = None;
        }
        sent
    }

    /// The vector of the search typed, asking for it if it's new (`None` while it's
    /// worked out, or with nothing typed).
    fn query(&mut self, search: &str) -> Option<&Vec<f32>> {
        let search = search.trim();
        if search.is_empty() {
            self.query = None;
            return None;
        }
        if self.query.as_ref().is_none_or(|(q, _)| q != search)
            && self.send(Job::Text(search.to_owned()))
        {
            self.query = Some((search.to_owned(), None));
        }
        self.query.as_ref().and_then(|(_, v)| v.as_ref())
    }
}

impl Clipart {
    /// Tagging, once a frame whether the Library is shown or not: takes in what the add-on
    /// answered, and hands it every picture in the Library not looked at yet. The Library
    /// is read here too when it hasn't been shown.
    pub fn follow_tagging(&mut self, ctx: &egui::Context, importable: &super::Importable) {
        let done: Vec<Done> = (self.recognition.worker.as_ref())
            .map_or_else(Vec::new, |w| w.done.try_iter().collect());
        for done in done {
            self.took(done);
        }
        let waiting = |r: &Recognition| {
            !r.asked.is_empty() || r.query.as_ref().is_some_and(|(_, v)| v.is_none())
        };
        if waiting(&self.recognition) {
            ctx.request_repaint_after(Duration::from_millis(500));
        }
        self.recognition.vectors.save_now_and_then();
        if !from_pictures() || self.folders.is_empty() || !self.recognition.installed() {
            return;
        }
        // the Library tab reads the folders while it's shown; before that, read them here
        if self.listing.is_none() || self.reading.is_some() {
            self.refresh(ctx, importable);
        } else if let Err(e) = self.learn() {
            self.trouble = Some(e);
        }
        if (self.recognition.scanned).is_none_or(|t| t.elapsed() >= SCAN_EVERY)
            && let Some((roots, at, listing)) = self.listing.take()
        {
            self.recognition.scanned = Some(Instant::now());
            let all: Vec<&Entry> = listing.entries.iter().collect();
            self.ask_pictures(&all);
            self.listing = Some((roots, at, listing));
        }
        if waiting(&self.recognition) {
            ctx.request_repaint_after(Duration::from_millis(500));
        }
    }

    /// While pictures are being looked at: how many of the Library's are done, of all.
    pub fn tagging(&self) -> Option<(usize, usize)> {
        let r = &self.recognition;
        (!r.asked.is_empty()).then(|| (r.pictures.saturating_sub(r.asked.len()), r.pictures))
    }

    /// Hands over every picture of `all` that hasn't been looked at, and counts them all.
    fn ask_pictures(&mut self, all: &[&Entry]) {
        let mut pictures = 0;
        for entry in all {
            if entry.missing || !pictured(entry) {
                continue;
            }
            let Some(fingerprint) = self.index.current_fingerprint(&entry.file, entry.seen) else {
                continue;
            };
            pictures += 1;
            let Some(fingerprint) = self.unlooked(entry, fingerprint) else {
                continue;
            };
            let (stamp, how) = self.preview_of(entry);
            let look = Look {
                file: entry.file.clone(),
                fingerprint: fingerprint.clone(),
                picture: source(entry),
                stamp,
                how,
            };
            if !self.recognition.send(Job::Picture(look)) {
                break;
            }
            self.recognition.asked.insert(fingerprint);
        }
        self.recognition.pictures = pictures;
    }

    /// `entry`'s `fingerprint`, when its picture hasn't been looked at and isn't being.
    fn unlooked(&self, entry: &Entry, fingerprint: &Fingerprint) -> Option<Fingerprint> {
        let looked = self.index.pictured_of(&entry.file).is_some()
            && self.recognition.vectors.get(fingerprint).is_some();
        (!looked
            && !self.recognition.asked.contains(fingerprint)
            && !self.recognition.failed.contains(fingerprint))
        .then(|| fingerprint.clone())
    }

    /// Takes in one answer.
    fn took(&mut self, done: Done) {
        let recognition = &mut self.recognition;
        match done {
            Done::Ready(ready) => recognition.ready = Some(ready),
            Done::Picture(look, answer) => {
                recognition.asked.remove(&look.fingerprint);
                // one picture it can't read is said on its tile's pop-up next time; the
                // rest go on
                let (vector, tags) = answer.unwrap_or_default();
                if vector.is_empty() {
                    // not looked at again each scan
                    recognition.failed.insert(look.fingerprint.clone());
                } else {
                    recognition.vectors.insert(&look.fingerprint, vector);
                }
                let accept = search::accepting_all() && !tags.is_empty();
                self.index
                    .set_pictured(&look.fingerprint, &look.file, tags.clone());
                if accept {
                    for tag in &tags {
                        let one = std::slice::from_ref(&look.file);
                        if let Err(e) = self.index.add_tag(one, tag) {
                            self.trouble = Some(e);
                        }
                    }
                }
            }
            Done::Text(text, answer) => {
                if let Some((q, v)) = &mut recognition.query
                    && *q == text
                {
                    *v = Some(answer.unwrap_or_default());
                }
            }
            Done::Stopped(why) => {
                recognition.worker = None;
                recognition.asked.clear();
                recognition.query = None;
                recognition.stopped = Some((Instant::now(), why.clone()));
                self.trouble = Some(tr!("clipart-adv-lib-tag-stopped", error = why));
            }
        }
    }

    /// Of `rest` (files shown but for the search's words), those whose pictures look like
    /// what was searched for, likeliest first; marked "looks like".
    pub(super) fn looking_like<'a>(&mut self, rest: Vec<&'a Entry>) -> Vec<&'a Entry> {
        self.recognition.looks_like.clear();
        if !self.recognition.installed() {
            return vec![];
        }
        let search = self.search.replace('"', " ");
        let (Some(text), Some(ready)) = (
            self.recognition.query(&search).cloned(),
            self.recognition.ready,
        ) else {
            return vec![];
        };
        let mut alike: Vec<(&Entry, f32)> = rest
            .into_iter()
            .filter_map(|e| {
                let fingerprint = self.index.fingerprint_of(&e.file)?;
                let picture = self.recognition.vectors.get(fingerprint)?;
                let likely = ready.likelihood(&text, picture);
                (likely >= ready.threshold).then_some((e, likely))
            })
            .collect();
        alike.sort_by(|a, b| b.1.total_cmp(&a.1));
        let alike: Vec<&Entry> = alike.into_iter().map(|(e, _)| e).collect();
        self.recognition.looks_like = alike.iter().map(|e| e.file.clone()).collect();
        alike
    }
}

/// Whether `entry` has a picture to look at: a model's preview or a picture (not a
/// drawing).
fn pictured(entry: &Entry) -> bool {
    let extension = preview::extension(&entry.file);
    preview::MODELS.contains(&extension.as_str())
        || entry.picture.is_some()
        || super::BITMAPS.contains(&extension.as_str())
}

/// What `entry`'s preview is made from, as its tile's is: a picture is its own; a model
/// is drawn (`None`), or shown by the picture beside it.
fn source(entry: &Entry) -> Option<PathBuf> {
    let extension = preview::extension(&entry.file);
    let alone = super::BITMAPS.contains(&extension.as_str()) && entry.picture.is_none();
    if alone {
        Some(entry.file.clone())
    } else {
        entry.picture.clone()
    }
}

/// The "looks like" mark on a tile shown because its picture looks like the search.
pub(super) fn badge(ui: &egui::Ui, clipart: &Clipart, file: &Path, rect: egui::Rect) {
    if !clipart.recognition.looks_like.contains(file) {
        return;
    }
    let text = tr!("clipart-looks-like");
    let font = egui::FontId::proportional(10.0);
    let painter = ui.painter_at(rect);
    let galley = painter.layout_no_wrap(text, font, ui.visuals().strong_text_color());
    let at = rect.left_bottom() + egui::vec2(3.0, -3.0 - galley.size().y);
    let back = egui::Rect::from_min_size(at, galley.size()).expand(2.0);
    painter.rect_filled(
        back,
        3.0,
        ui.visuals().extreme_bg_color.gamma_multiply(0.85),
    );
    painter.galley(at, galley, ui.visuals().strong_text_color());
}

/// Retag, in a file's menu when the add-on is installed: forget what was seen in the
/// pictures of `files`, so it looks again.
pub(super) fn menu(ui: &mut egui::Ui, clipart: &mut Clipart, files: &[PathBuf]) {
    if !clipart.recognition.installed() {
        return;
    }
    if ui
        .button(tr!("clipart-retag"))
        .on_hover_hint(tr!("clipart-retag-hint"))
        .clicked()
    {
        for file in files {
            if let Some(f) = clipart.index.fingerprint_of(file).cloned() {
                clipart.recognition.vectors.remove(&f);
                clipart.recognition.failed.remove(&f);
            }
        }
        clipart.recognition.stopped = None;
        if let Err(e) = clipart.index.forget_pictured(files) {
            clipart.trouble = Some(e);
        }
        ui.close();
    }
}

/// Starts the program and the thread that talks to it.
fn start(program: PathBuf, keep: Option<PathBuf>, previews: Option<PathBuf>) -> Worker {
    let (send, jobs) = channel();
    let (tell, done) = channel();
    let spawned = std::thread::Builder::new()
        .name("adv-lib-tag".into())
        .spawn(move || {
            // the Library's work gives way to everything else
            powerwhittle_priority::lower_this_thread();
            let why = talk(&program, keep.as_deref(), previews.as_deref(), &jobs, &tell)
                .err()
                .unwrap_or_else(|| tr!("clipart-adv-lib-tag-ended"));
            let _ = tell.send(Done::Stopped(why));
        });
    if let Err(e) = spawned {
        let (tell, done) = channel();
        let _ = tell.send(Done::Stopped(e.to_string()));
        return Worker { send, done };
    }
    Worker { send, done }
}

/// Runs the program and passes `jobs` to it until PowerWhittle closes (or it stops).
fn talk(
    program: &Path,
    keep: Option<&Path>,
    previews: Option<&Path>,
    jobs: &Receiver<Job>,
    tell: &Sender<Done>,
) -> Result<(), String> {
    let mut command = std::process::Command::new(program);
    command
        .arg("serve")
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped());
    if let Some(keep) = keep {
        let _ = std::fs::create_dir_all(keep);
        command.env("POWERWHITTLE_ADV_LIB_TAG_CACHE", keep);
    }
    // tagging runs in the background: half the cores, so the computer stays responsive
    command.env("RAYON_NUM_THREADS", threads().to_string());
    // lowered as a whole, on every system: it gives way to the desktop and to PowerWhittle
    powerwhittle_priority::lower_program(&mut command);
    let mut child = command.spawn().map_err(|e| e.to_string())?;
    let said = Running {
        child: &mut child,
        tell,
        previews,
    }
    .serve(jobs);
    let _ = child.kill();
    let _ = child.wait();
    said
}

/// The program running, while it is talked to.
struct Running<'a> {
    child: &'a mut std::process::Child,
    tell: &'a Sender<Done>,
    previews: Option<&'a Path>,
}

impl Running<'_> {
    fn serve(self, jobs: &Receiver<Job>) -> Result<(), String> {
        let mut input = self.child.stdin.take().ok_or("no input")?;
        let mut output = BufReader::new(self.child.stdout.take().ok_or("no output")?);
        let mut line = String::new();
        // nothing more to read: the program stopped, and says why on its error output
        let mut read = |line: &mut String| {
            line.clear();
            matches!(output.read_line(line), Ok(n) if n > 0)
        };
        if !read(&mut line) {
            return Err(said_by(self.child));
        }
        let ready: Ready = serde_json::from_str(&line).map_err(|e| e.to_string())?;
        let _ = self.tell.send(Done::Ready(ready));
        // the jobs end when PowerWhittle closes
        let mut pictures = VecDeque::new();
        while let Some(job) = next(jobs, &mut pictures) {
            // pictures wait while a calculation someone is waiting on runs (a search's words don't:
            // someone is waiting on those too)
            while matches!(job, Job::Picture(_)) && powerwhittle_core::work::waited_on() {
                powerwhittle_core::work::waiting(|| std::thread::sleep(Duration::from_millis(250)));
            }
            let request = match &job {
                // drawn, if not kept, in turn with the Library's other file work
                Job::Picture(look) => match super::limits::in_turn(|| {
                    preview::kept_file(
                        &look.file,
                        look.picture.as_deref(),
                        self.previews,
                        // the larger preview the tiles keep: the program fits it to its own size
                        ready.picture_size.max(preview::LARGE),
                        look.stamp,
                        &look.how,
                    )
                }) {
                    Ok(file) => format!("picture {}\n", file.display()),
                    Err(e) => {
                        if let Job::Picture(look) = job {
                            let _ = self.tell.send(Done::Picture(look, Err(e)));
                        }
                        continue;
                    }
                },
                Job::Text(text) => format!("text {}\n", one_line(text)),
            };
            let sent = input
                .write_all(request.as_bytes())
                .and_then(|()| input.flush());
            if sent.is_err() || !read(&mut line) {
                return Err(said_by(self.child));
            }
            let answer: Answer = serde_json::from_str(&line).unwrap_or_default();
            let answer = match answer.error {
                Some(e) => Err(e),
                None => Ok(answer),
            };
            let told = match job {
                Job::Picture(look) => {
                    let seen =
                        answer.map(|a| (a.vector, a.tags.into_iter().map(|t| t.tag).collect()));
                    self.tell.send(Done::Picture(look, seen))
                }
                Job::Text(text) => self.tell.send(Done::Text(text, answer.map(|a| a.vector))),
            };
            if told.is_err() {
                break;
            }
        }
        let _ = input.write_all(b"quit\n");
        Ok(())
    }
}

/// The next job: a search before any picture, then the pictures in the order handed over.
/// `None` once PowerWhittle closes.
fn next(jobs: &Receiver<Job>, pictures: &mut VecDeque<Look>) -> Option<Job> {
    loop {
        match jobs.try_recv() {
            Ok(Job::Picture(look)) => pictures.push_back(look),
            Ok(text) => return Some(text),
            Err(TryRecvError::Disconnected) => return None,
            Err(TryRecvError::Empty) => break,
        }
    }
    match pictures.pop_front() {
        Some(look) => Some(Job::Picture(look)),
        None => jobs.recv().ok(),
    }
}

/// What the program said on its error output before it stopped.
fn said_by(child: &mut std::process::Child) -> String {
    let mut said = String::new();
    if let Some(mut e) = child.stderr.take() {
        let _ = std::io::Read::read_to_string(&mut e, &mut said);
    }
    match said.trim() {
        "" => tr!("clipart-adv-lib-tag-ended"),
        said => said.to_owned(),
    }
}

/// How many threads the add-on's program may use: half the computer's cores, at least one.
fn threads() -> usize {
    (powerwhittle_core::work::cores() / 2).max(1)
}

/// `text` on one line, as the program reads requests.
fn one_line(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

#[cfg(test)]
mod tests;
