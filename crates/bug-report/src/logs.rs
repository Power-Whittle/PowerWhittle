//! PowerWhittle's log: what the app, wgpu, winit and eframe say, kept in memory for bug
//! reports and written to `powerwhittle.log` (the last five runs' logs are kept, the one
//! before as `powerwhittle.1.log` and so on); and on a panic, `crash.log`, which the next
//! start offers to report.
//!
//! How much is written is set per area (tools, UI, toolpaths, G-code, reliefs, files) by
//! `POWERWHITTLE_LOG`, read by [`Levels::parse`], or for one run by `-v N`
//! ([`Levels::verbosity`]); `-n` shows the lines on the terminal too, which is quiet otherwise.
//! Whatever is written, the last 20,000 Debug
//! lines and up are kept in memory, and saved as `error-<time>.log` when an error is
//! logged, the app panics, or a bug is reported, so the file shows what led up to it.
//!
//! What the app does is traced here too: [`step`] logs a tool being used, and [`doing`]
//! logs a longer job's start and how it ended, and holds it as running meanwhile, so a crash
//! log says what was running when it crashed (and the step it was on), not only the panic.

use log::{Level, LevelFilter};
use std::collections::VecDeque;
use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Mutex, OnceLock, PoisonError};
use std::time::{Duration, Instant};

/// The log lines kept for a report.
const KEPT_LINES: usize = 200;
/// The log file, started afresh each run, the runs before moved along ([`rotate`]).
const LOG_FILE: &str = "powerwhittle.log";
/// How many runs' logs are kept, this one's included.
const RUNS_KEPT: usize = 5;
/// What a panic leaves for the next start.
const CRASH_FILE: &str = "crash.log";
/// The Debug lines and up kept in memory for an `error-<time>.log`, whatever is written.
const DETAIL_LINES: usize = 20_000;
/// How many `error-<time>.log` files are kept, newest first.
const DETAIL_FILES_KEPT: usize = 10;
/// The least time between two `error-<time>.log` files written for an error, so an error
/// logged again and again writes one, not hundreds.
const DETAIL_GAP: Duration = Duration::from_secs(10);
/// The target [`step`] and [`doing`] log under: the tools area.
const TRACE: &str = "powerwhittle::trace";

/// The crash log's list of what was running.
pub const DOING_HEADING: &str = "Doing when it crashed:\n";
/// Between a job and the step it was on, in that list.
pub const STAGE_MARK: &str = " — now: ";

static RECENT: Mutex<VecDeque<String>> = Mutex::new(VecDeque::new());
static FILE: Mutex<Option<std::fs::File>> = Mutex::new(None);

/// What the job says it is on now.
type Stage = Box<dyn Fn() -> String + Send>;

/// The jobs running now, by number, oldest first.
static DOING: Mutex<Vec<(u64, String, Option<Stage>)>> = Mutex::new(Vec::new());
static NEXT: AtomicU64 = AtomicU64::new(0);

/// Logs a tool being used: `what` it is and how it is used ("Tool: Pocket Toolpath").
pub fn step(what: &str) {
    log::info!(target: TRACE, "{what}");
}

/// A job running: logged as started now, and as finished, failed or stopped when it ends,
/// with how long it took; while it runs a crash log names it.
#[must_use = "the job counts as running until this is dropped"]
pub struct Doing {
    number: u64,
    what: String,
    started: Instant,
    ended: bool,
}

/// Starts job `what` ("Calculating Pocket Toolpath").
pub fn doing(what: &str) -> Doing {
    doing_in(what, None)
}

/// Starts job `what`, `stage` saying the step it is on whenever a crash log asks.
pub fn doing_with(what: &str, stage: impl Fn() -> String + Send + 'static) -> Doing {
    doing_in(what, Some(Box::new(stage)))
}

fn doing_in(what: &str, stage: Option<Stage>) -> Doing {
    let number = NEXT.fetch_add(1, Ordering::Relaxed);
    log::info!(target: TRACE, "Started: {what}");
    if let Ok(mut doing) = DOING.lock() {
        doing.push((number, what.to_owned(), stage));
    }
    Doing {
        number,
        what: what.to_owned(),
        started: Instant::now(),
        ended: false,
    }
}

impl Doing {
    /// It worked: `result` says what came of it ("12 toolpath moves"), if anything.
    pub fn finished(mut self, result: &str) {
        self.end("Finished", result);
    }

    /// It went wrong: `why`.
    pub fn failed(mut self, why: &str) {
        self.end("Failed", why);
    }

    fn end(&mut self, how: &str, note: &str) {
        self.ended = true;
        let took = self.started.elapsed().as_secs_f64();
        let note = if note.is_empty() {
            String::new()
        } else {
            format!(": {note}")
        };
        let line = format!("{how}: {} in {took:.2} s{note}", self.what);
        if how == "Failed" {
            log::warn!(target: TRACE, "{line}");
        } else {
            log::info!(target: TRACE, "{line}");
        }
    }
}

impl Drop for Doing {
    fn drop(&mut self) {
        if !self.ended {
            self.end("Stopped", "");
        }
        if let Ok(mut doing) = DOING.lock() {
            doing.retain(|(n, ..)| *n != self.number);
        }
    }
}

/// What is running now, one line each, oldest first, with the step each is on.
pub fn running() -> Vec<String> {
    // try_lock: a panic while the list was changing must still write its crash log
    DOING.try_lock().map_or_default(|doing| {
        doing
            .iter()
            .map(|(_, what, stage)| {
                let now = stage.as_ref().map_or_default(|s| s());
                if now.is_empty() {
                    what.clone()
                } else {
                    format!("{what}{STAGE_MARK}{now}")
                }
            })
            .collect()
    })
}

struct Logger;

/// Whether a log record's `target` is PowerWhittle's own (its crates are `powerwhittle_…`,
/// the app `powerwhittle`, its tools `cmd_…` and its file formats `fmt_…`), written from Info
/// up by default; everyone else's only from Warn.
fn ours(target: &str) -> bool {
    ["powerwhittle", "cmd_", "fmt_"]
        .iter()
        .any(|p| target.starts_with(p))
}

/// The parts of PowerWhittle whose log level can be set alone.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Area {
    Tools,
    Ui,
    Toolpaths,
    Gcode,
    Reliefs,
    Files,
}

/// Each area by its name in `POWERWHITTLE_LOG`.
const AREAS: [(&str, Area); 6] = [
    ("tools", Area::Tools),
    ("ui", Area::Ui),
    ("toolpaths", Area::Toolpaths),
    ("gcode", Area::Gcode),
    ("reliefs", Area::Reliefs),
    ("files", Area::Files),
];

/// The calculations, turned up to Trace by the `trace` preset.
const CALCULATIONS: [Area; 3] = [Area::Toolpaths, Area::Gcode, Area::Reliefs];

/// The area a log `target` is in, if any: tools is what [`step`] and [`doing`] log; toolpaths
/// the toolpath tools (`cmd_…toolpath…`); G-code the post processors; reliefs the relief tools
/// and the Depth add-on; files opening, saving, importing, exporting and backups; UI the rest
/// of the app.
fn area_of(target: &str) -> Option<Area> {
    let krate = target.split("::").next().unwrap_or_default();
    let within = |path: &str| {
        target
            .strip_prefix(path)
            .is_some_and(|rest| rest.is_empty() || rest.starts_with("::"))
    };
    let tool_about = |word: &str| krate.starts_with("cmd_") && krate.contains(word);
    Some(if within(TRACE) {
        Area::Tools
    } else if tool_about("toolpath") {
        Area::Toolpaths
    } else if krate == "powerwhittle_post" {
        Area::Gcode
    } else if tool_about("relief") || krate == "powerwhittle_depth" {
        Area::Reliefs
    } else if krate.starts_with("fmt_")
        || krate == "powerwhittle_backup"
        || within("powerwhittle_core::file")
        || within("powerwhittle::files")
    {
        Area::Files
    } else if krate == "powerwhittle" {
        Area::Ui
    } else {
        return None;
    })
}

/// How much is written to the log: by default PowerWhittle's own from Info up and everyone
/// else's from Warn up (wgpu's Info is a flood), each area set alone when asked.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Levels {
    ours: LevelFilter,
    others: LevelFilter,
    areas: [Option<LevelFilter>; AREAS.len()],
}

impl Default for Levels {
    fn default() -> Self {
        Self {
            ours: LevelFilter::Info,
            others: LevelFilter::Warn,
            areas: [None; AREAS.len()],
        }
    }
}

impl Levels {
    /// The levels `spec` asks for, in `POWERWHITTLE_LOG`'s form, and the parts of it not
    /// understood (left out, to be warned of). Items are split by commas, later ones winning:
    /// a level for all of ours (`debug`; others' stay at Warn unless it is quieter), an area's
    /// level (`toolpaths=trace`), or a preset: `trace` puts the calculations (toolpaths, G-code,
    /// reliefs) at Trace, and `trace+tools` those and the tools and UI too.
    pub fn parse(spec: &str) -> (Self, Vec<&str>) {
        let mut levels = Self::default();
        let mut ignored = Vec::new();
        for item in spec.split(',').map(str::trim).filter(|i| !i.is_empty()) {
            let preset: &[Area] = if item.eq_ignore_ascii_case("trace") {
                &CALCULATIONS
            } else if item.eq_ignore_ascii_case("trace+tools") {
                &[
                    Area::Toolpaths,
                    Area::Gcode,
                    Area::Reliefs,
                    Area::Tools,
                    Area::Ui,
                ]
            } else {
                &[]
            };
            for area in preset {
                levels.areas[*area as usize] = Some(LevelFilter::Trace);
            }
            if !preset.is_empty() {
                continue;
            }
            let Some((name, level)) = item.split_once('=') else {
                match item.parse::<LevelFilter>() {
                    Ok(level) => {
                        levels.ours = level;
                        levels.others = level.min(LevelFilter::Warn);
                    }
                    Err(_) => ignored.push(item),
                }
                continue;
            };
            let area = AREAS
                .iter()
                .find(|(n, _)| n.eq_ignore_ascii_case(name.trim()));
            match (area, level.trim().parse::<LevelFilter>()) {
                (Some((_, area)), Ok(level)) => levels.areas[*area as usize] = Some(level),
                _ => ignored.push(item),
            }
        }
        (levels, ignored)
    }

    /// The levels `-v n` asks for, 0 to 5: errors, warnings, news (the usual), detail, then
    /// detail with the `trace` preset, then with `trace+tools`. Others' lines stay at Warn, or
    /// quieter. `None` past 5.
    pub fn verbosity(n: u8) -> Option<Self> {
        let spec = [
            "error",
            "warn",
            "info",
            "debug",
            "debug,trace",
            "debug,trace+tools",
        ]
        .get(usize::from(n))?;
        Some(Self::parse(spec).0)
    }

    /// The level lines from `target` are written to the log at.
    fn of(&self, target: &str) -> LevelFilter {
        let base = if ours(target) { self.ours } else { self.others };
        area_of(target)
            .and_then(|area| self.areas[area as usize])
            .unwrap_or(base)
    }

    /// The finest level anything is logged at: Debug at least, for the lines kept in memory.
    fn finest(&self) -> LevelFilter {
        self.areas
            .iter()
            .flatten()
            .fold(self.ours.max(self.others), |finest, l| finest.max(*l))
            .max(LevelFilter::Debug)
    }
}

/// The levels set at [`install`].
static LEVELS: OnceLock<Levels> = OnceLock::new();
/// Whether the lines written are shown on the terminal too (`-n`); quiet otherwise.
static ECHO: AtomicBool = AtomicBool::new(false);

fn levels() -> Levels {
    LEVELS.get().copied().unwrap_or_default()
}

/// Where a line goes: to the log file (and a report's lines), to the lines kept in memory
/// for an `error-<time>.log`, or both.
#[derive(Clone, Copy, Debug)]
struct To {
    file: bool,
    detail: bool,
}

impl log::Log for Logger {
    /// Lines at or above their area's level, and our own Debug lines and up for the lines kept
    /// in memory.
    fn enabled(&self, metadata: &log::Metadata) -> bool {
        let (level, target) = (metadata.level(), metadata.target());
        level <= levels().of(target) || (level <= Level::Debug && ours(target))
    }

    fn log(&self, record: &log::Record) {
        let (level, target) = (record.level(), record.target());
        let file = level <= levels().of(target);
        // Trace is never kept in memory: it is only for an area asked for it, written
        let to = To {
            file,
            detail: level <= Level::Debug && (file || ours(target)),
        };
        if !to.file && !to.detail {
            return;
        }
        // ponytail: every Debug line of ours is formatted, written or not, so an error file
        // has them; if that shows in a profile, keep the record's parts and format on saving
        let said = hidden(format!("{level:5} {target}: {}", record.args()));
        // the same line again and again (a drag, a frame) is counted, not kept each time
        if let Some((repeats, before)) = repeated(&said, to) {
            let stamp = chrono::Local::now().format("%H:%M:%S%.3f");
            if repeats > 0 {
                keep(
                    format!("{stamp} (the line before came {repeats} more times)"),
                    before,
                );
            }
            let line = format!("{stamp} {said}");
            if to.file && ECHO.load(Ordering::Relaxed) {
                eprintln!("{line}");
            }
            keep(line, to);
        }
        if level == Level::Error && detail_due(Instant::now()) {
            let _ = save_detail("an error was logged");
        }
    }

    fn flush(&self) {
        if let Ok(mut file) = FILE.lock()
            && let Some(file) = file.as_mut()
        {
            let _ = file.flush();
        }
    }
}

/// The last line logged, how many times since it came again, and where it went.
static LAST: Mutex<(String, usize, To)> = Mutex::new((
    String::new(),
    0,
    To {
        file: false,
        detail: false,
    },
));

/// `None` when `said` is the line before over again (it is counted); else how many times
/// the line before came again, unsaid, and where it went (`said` going `to`).
fn repeated(said: &str, to: To) -> Option<(usize, To)> {
    let Ok(mut last) = LAST.lock() else {
        return Some((0, to));
    };
    if last.0 == said {
        last.1 += 1;
        return None;
    }
    let (repeats, before) = (last.1, last.2);
    *last = (said.to_owned(), 0, to);
    Some((repeats, before))
}

fn keep(line: String, to: To) {
    if to.detail
        && let Ok(mut detail) = DETAIL.lock()
    {
        if detail.len() == DETAIL_LINES {
            detail.pop_front();
        }
        detail.push_back(line.clone());
    }
    if !to.file {
        return;
    }
    if let Ok(mut file) = FILE.lock()
        && let Some(file) = file.as_mut()
    {
        let _ = writeln!(file, "{line}");
    }
    if let Ok(mut recent) = RECENT.lock() {
        if recent.len() == KEPT_LINES {
            recent.pop_front();
        }
        recent.push_back(line);
    }
}

/// The secrets kept out of the log ([`redact`]).
static SECRETS: Mutex<Vec<String>> = Mutex::new(Vec::new());
/// Shorter than this is no token or key, and hiding it would garble the log.
const SHORTEST_SECRET: usize = 8;

/// Keeps `secret` (an access token, an API key) out of every log line, crash log and error
/// file from now on, written `[hidden]` instead. Called wherever a secret is loaded or made.
pub fn redact(secret: &str) {
    let secret = secret.trim();
    if secret.len() < SHORTEST_SECRET {
        return;
    }
    let mut secrets = SECRETS.lock().unwrap_or_else(PoisonError::into_inner);
    if !secrets.iter().any(|s| s == secret) {
        secrets.push(secret.to_owned());
    }
}

/// `text` with every secret in it hidden.
fn hidden(text: String) -> String {
    let secrets = SECRETS.lock().unwrap_or_else(PoisonError::into_inner);
    secrets.iter().fold(text, |text, secret| {
        if text.contains(secret.as_str()) {
            text.replace(secret.as_str(), "[hidden]")
        } else {
            text
        }
    })
}

/// Run `n`'s log: this run's is `powerwhittle.log`, the one before `powerwhittle.1.log`, and on.
fn run_log(n: usize) -> String {
    if n == 0 {
        LOG_FILE.to_owned()
    } else {
        format!("powerwhittle.{n}.log")
    }
}

/// Moves the earlier runs' logs in `dir` along one, dropping the oldest of [`RUNS_KEPT`], so
/// this run's log starts afresh and the last runs' are kept.
fn rotate(dir: &Path) {
    for n in (1..RUNS_KEPT).rev() {
        // replaces the oldest; a log not there (a first run) is nothing to move
        let _ = std::fs::rename(dir.join(run_log(n - 1)), dir.join(run_log(n)));
    }
}

/// Our Debug lines and up (and others' written ones), the newest [`DETAIL_LINES`], for an
/// `error-<time>.log`.
static DETAIL: Mutex<VecDeque<String>> = Mutex::new(VecDeque::new());
/// The log folder, for `error-<time>.log` files.
static DIR: OnceLock<PathBuf> = OnceLock::new();
/// When an error last saved an `error-<time>.log`.
static LAST_DETAIL: Mutex<Option<Instant>> = Mutex::new(None);

/// Whether an error logged `now` saves an `error-<time>.log`: not within [`DETAIL_GAP`] of
/// the last one.
fn detail_due(now: Instant) -> bool {
    let Ok(mut last) = LAST_DETAIL.lock() else {
        return false;
    };
    if last.is_some_and(|t| now.duration_since(t) < DETAIL_GAP) {
        return false;
    }
    *last = Some(now);
    true
}

/// Saves the lines kept in memory, Debug and up, as `error-<time>.log` in the log folder,
/// headed with `why` ("a bug was reported"); where it went, if it could. Done when an error
/// is logged, when the app panics, and when a bug is reported.
pub fn save_detail(why: &str) -> Option<PathBuf> {
    let lines = DETAIL.lock().ok().map(|d| joined(&d))?;
    write_detail(why, &lines)
}

fn joined(lines: &VecDeque<String>) -> String {
    lines.iter().cloned().collect::<Vec<_>>().join("\n")
}

fn write_detail(why: &str, lines: &str) -> Option<PathBuf> {
    let dir = DIR.get()?;
    let stamp = chrono::Local::now().format("%Y-%m-%d-%H%M%S%.3f");
    // an error and a panic (or a report) in the same millisecond each keep their own
    let (path, mut file) = (0..10).find_map(|n| {
        let path = if n == 0 {
            dir.join(format!("error-{stamp}.log"))
        } else {
            dir.join(format!("error-{stamp}-{n}.log"))
        };
        let file = std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&path);
        file.ok().map(|f| (path, f))
    })?;
    let head = hidden(format!(
        "Saved because {why}: the log's lines from Debug up before it, oldest first \
         (at most {DETAIL_LINES})."
    ));
    writeln!(file, "{head}\n{lines}").ok()?;
    prune_details(dir);
    Some(path)
}

/// Removes all but the newest [`DETAIL_FILES_KEPT`] `error-<time>.log` files in `dir`.
fn prune_details(dir: &Path) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    let mut saved: Vec<PathBuf> = entries
        .flatten()
        .map(|e| e.path())
        .filter(|p| {
            p.file_name()
                .and_then(|n| n.to_str())
                .is_some_and(|n| n.starts_with("error-"))
                && p.extension().is_some_and(|e| e == "log")
        })
        .collect();
    // the time in the name sorts as the time it was saved
    saved.sort();
    for old in saved.iter().rev().skip(DETAIL_FILES_KEPT) {
        let _ = std::fs::remove_file(old);
    }
}

/// Starts the log (in `dir`, when there is one) at the levels `POWERWHITTLE_LOG` asks for,
/// and the crash log for a panic. Once, at startup.
pub fn install(dir: Option<&Path>, echo: bool, verbosity: Option<u8>) {
    if let Some(levels) = verbosity.and_then(Levels::verbosity) {
        start(dir, levels, echo);
        log::info!(
            "log level -v {} for this run",
            verbosity.unwrap_or_default()
        );
        return;
    }
    let spec = std::env::var("POWERWHITTLE_LOG").unwrap_or_default();
    let (levels, ignored) = Levels::parse(&spec);
    start(dir, levels, echo);
    if !spec.trim().is_empty() {
        log::info!("POWERWHITTLE_LOG={spec}");
    }
    if !ignored.is_empty() {
        let areas: Vec<&str> = AREAS.iter().map(|(name, _)| *name).collect();
        log::warn!(
            "POWERWHITTLE_LOG: left out {} (the areas are {})",
            ignored.join(", "),
            areas.join(", ")
        );
    }
}

/// [`install`] with `levels` given; tests call it, each in a process of its own (nextest).
fn start(dir: Option<&Path>, levels: Levels, echo: bool) {
    ECHO.store(echo, Ordering::Relaxed);
    let _ = LEVELS.set(levels);
    if log::set_logger(&Logger).is_ok() {
        log::set_max_level(levels.finest());
    }
    let dir = dir.filter(|d| std::fs::create_dir_all(d).is_ok());
    if let Some(dir) = dir {
        rotate(dir);
        let _ = DIR.set(dir.to_owned());
        if let Ok(mut file) = FILE.lock() {
            *file = std::fs::File::create(dir.join(LOG_FILE)).ok();
        }
    }
    let crash = dir.map(|d| d.join(CRASH_FILE));
    // what computer this is, read now (on a Mac or Windows that runs a small program) so a
    // crash log can say it without waiting; not logged, as it goes only when the person says
    std::thread::spawn(|| {
        crate::system::this();
    });
    let default = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        if let Some(path) = &crash {
            let _ = std::fs::write(path, crash_text(&info.to_string()));
        }
        // try_lock: a panic while a line was being kept must not wait on itself
        if let Ok(lines) = DETAIL.try_lock().map(|d| joined(&d)) {
            let _ = write_detail(&format!("the app crashed ({info})"), &lines);
        }
        default(info);
    }));
}

/// The log so far, oldest line first.
pub fn recent() -> String {
    // try_lock: a panic while a line was being kept must still write its crash log
    RECENT
        .try_lock()
        .map_or_default(|lines| lines.iter().cloned().collect::<Vec<_>>().join("\n"))
}

/// What follows the app's name at the start of a crash log's first line (`PowerWhittle 0.7.10
/// on linux crashed: …`). A log written before the rename, and sent after the update, starts
/// with `Cut Craft` instead.
pub fn after_app_name(line: &str) -> Option<&str> {
    line.strip_prefix("PowerWhittle ")
        .or_else(|| line.strip_prefix("Cut Craft "))
}

/// What a crash log says: the version and system, the panic and where, what was running
/// then, how it got there, and the log up to it.
fn crash_text(panic: &str) -> String {
    let running = running();
    let doing = if running.is_empty() {
        String::new()
    } else {
        let list: String = running.iter().flat_map(|r| ["- ", r, "\n"]).collect();
        format!("{DOING_HEADING}{list}\n")
    };
    // read at startup: a crash must not wait to ask the system
    let (os, system) = match crate::system::this_if_read() {
        Some(system) => {
            let mut lines = system.lines();
            if let Some(graphics) = crate::system::graphics() {
                lines.push(format!("Graphics: {graphics}"));
            }
            (system.short(), lines.join("\n"))
        }
        None => (std::env::consts::OS.to_owned(), String::new()),
    };
    // after the backtrace: the service groups crashes by what comes before it, and the
    // same crash on two computers is one crash
    let system = if system.is_empty() {
        system
    } else {
        format!("{system}\n\n")
    };
    // the panic or a job's step may carry a secret the log lines had hidden
    hidden(format!(
        "PowerWhittle {} on {os} crashed: {panic}\n\n{doing}Backtrace:\n{}\n\n{system}Log:\n{}\n",
        env!("CARGO_PKG_VERSION"),
        std::backtrace::Backtrace::force_capture(),
        recent()
    ))
}

/// Puts crash log `text` back in `dir`, to be taken at the next start (a report that could
/// not be sent yet).
pub fn put_back_crash(dir: &Path, text: &str) -> std::io::Result<()> {
    std::fs::write(dir.join(CRASH_FILE), text)
}

/// The crash log the last run left in `dir`, taken so it is offered once.
pub fn take_crash(dir: &Path) -> Option<String> {
    let path = dir.join(CRASH_FILE);
    let text = std::fs::read_to_string(&path).ok()?;
    let _ = std::fs::remove_file(path);
    Some(text)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn our_own_info_lines_are_kept_after_the_rename() {
        for target in [
            "powerwhittle",
            "powerwhittle::app",
            "powerwhittle_core::file",
            "powerwhittle::trace",
            "cmd_pocket_toolpath",
            "fmt_import_svg::read",
        ] {
            assert!(ours(target), "{target}");
        }
        for target in ["wgpu_core::device", "naga", "eframe"] {
            assert!(!ours(target), "{target}");
        }
    }

    /// A folder of its own for test `name`, empty.
    fn scratch(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("pw-logs-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    /// The `error-<time>.log` files in `dir`, oldest first.
    fn detail_files(dir: &Path) -> Vec<PathBuf> {
        let mut files: Vec<PathBuf> = std::fs::read_dir(dir)
            .unwrap()
            .flatten()
            .map(|e| e.path())
            .filter(|p| p.to_string_lossy().contains("error-"))
            .collect();
        files.sort();
        files
    }

    fn read(path: &Path) -> String {
        std::fs::read_to_string(path).unwrap()
    }

    #[test]
    fn starting_keeps_the_last_five_runs_logs() {
        let dir = scratch("runs");
        for run in 0..7 {
            rotate(&dir);
            std::fs::write(dir.join(LOG_FILE), format!("run {run}")).unwrap();
        }
        assert_eq!(read(&dir.join("powerwhittle.log")), "run 6");
        for (n, run) in [(1, 5), (2, 4), (3, 3), (4, 2)] {
            assert_eq!(
                read(&dir.join(format!("powerwhittle.{n}.log"))),
                format!("run {run}")
            );
        }
        assert_eq!(
            std::fs::read_dir(&dir).unwrap().count(),
            RUNS_KEPT,
            "the oldest dropped"
        );
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn each_target_is_in_its_area() {
        for (target, area) in [
            (TRACE, Some(Area::Tools)),
            ("powerwhittle::view3d", Some(Area::Ui)),
            ("powerwhittle", Some(Area::Ui)),
            ("cmd_pocket_toolpath", Some(Area::Toolpaths)),
            ("cmd_3d_finishing_toolpath::drop", Some(Area::Toolpaths)),
            ("powerwhittle_post::grbl", Some(Area::Gcode)),
            ("cmd_relief_from_photo", Some(Area::Reliefs)),
            ("powerwhittle_depth", Some(Area::Reliefs)),
            ("fmt_import_svg", Some(Area::Files)),
            ("powerwhittle_core::file", Some(Area::Files)),
            ("powerwhittle::files::recent", Some(Area::Files)),
            ("powerwhittle_backup", Some(Area::Files)),
            ("powerwhittle::tracer", Some(Area::Ui)),
            ("powerwhittle_core::filed", None),
            ("cmd_draw_circle", None),
            ("wgpu_core::device", None),
        ] {
            assert_eq!(area_of(target), area, "{target}");
        }
    }

    #[test]
    fn powerwhittle_log_sets_a_level_for_each_area_alone() {
        let (levels, ignored) = Levels::parse("");
        assert_eq!((levels, ignored.len()), (Levels::default(), 0));
        assert_eq!(levels.of("powerwhittle::view3d"), LevelFilter::Info);
        assert_eq!(levels.of("cmd_pocket_toolpath"), LevelFilter::Info);
        assert_eq!(levels.of("wgpu_core::device"), LevelFilter::Warn);
        assert_eq!(levels.finest(), LevelFilter::Debug, "Debug kept in memory");

        let (levels, ignored) = Levels::parse("debug, toolpaths=trace,colours=debug,gcode=loud");
        assert_eq!(ignored, ["colours=debug", "gcode=loud"]);
        assert_eq!(levels.of("cmd_pocket_toolpath"), LevelFilter::Trace);
        assert_eq!(levels.of("powerwhittle_post::grbl"), LevelFilter::Debug);
        assert_eq!(levels.of("powerwhittle::view3d"), LevelFilter::Debug);
        assert_eq!(
            levels.of("wgpu_core::device"),
            LevelFilter::Warn,
            "not a flood"
        );
        assert_eq!(levels.finest(), LevelFilter::Trace);

        let (levels, _) = Levels::parse("files=error,error,ui=info");
        assert_eq!(levels.of("fmt_import_svg"), LevelFilter::Error);
        assert_eq!(levels.of("powerwhittle_core::compute"), LevelFilter::Error);
        assert_eq!(levels.of("powerwhittle::view3d"), LevelFilter::Info);
        assert_eq!(
            levels.of("wgpu_core::device"),
            LevelFilter::Error,
            "quieter too"
        );
    }

    #[test]
    fn the_trace_presets_turn_up_the_calculations_and_then_the_tools_and_ui() {
        let (calculations, ignored) = Levels::parse("trace");
        assert_eq!(ignored, [""; 0]);
        for target in [
            "cmd_pocket_toolpath",
            "powerwhittle_post",
            "cmd_relief_from_photo",
        ] {
            assert_eq!(calculations.of(target), LevelFilter::Trace, "{target}");
        }
        for target in [
            TRACE,
            "powerwhittle::view3d",
            "fmt_import_svg",
            "powerwhittle_core",
        ] {
            assert_eq!(calculations.of(target), LevelFilter::Info, "{target}");
        }
        let (all, ignored) = Levels::parse("trace+tools");
        assert_eq!(ignored, [""; 0]);
        for target in [TRACE, "powerwhittle::view3d", "cmd_pocket_toolpath"] {
            assert_eq!(all.of(target), LevelFilter::Trace, "{target}");
        }
        assert_eq!(all.of("fmt_import_svg"), LevelFilter::Info);
        assert_eq!(all.of("wgpu_core::device"), LevelFilter::Warn);
    }

    #[test]
    fn a_line_below_its_area_s_level_is_not_written() {
        let dir = scratch("areas");
        start(
            Some(&dir),
            Levels::parse("toolpaths=warn,ui=debug").0,
            false,
        );
        assert_eq!(log::max_level(), LevelFilter::Debug);
        log::info!(target: "cmd_pocket_toolpath", "pocket under its level");
        log::warn!(target: "cmd_pocket_toolpath", "pocket at its level");
        log::debug!(target: "powerwhittle::view3d", "view at its level");
        log::info!(target: "wgpu_core::device", "a flood");
        let written = read(&dir.join(LOG_FILE));
        assert!(!written.contains("pocket under its level"), "{written}");
        assert!(written.contains("pocket at its level"), "{written}");
        assert!(written.contains("view at its level"), "{written}");
        assert!(!written.contains("a flood"), "{written}");
    }

    #[test]
    fn each_verbosity_writes_more_than_the_one_before() {
        let at = |n: u8, target: &str| Levels::verbosity(n).unwrap().of(target);
        let (ours, tool, pocket, wgpu) = (
            "powerwhittle::view3d",
            TRACE,
            "cmd_pocket_toolpath",
            "wgpu_core::device",
        );
        assert_eq!(at(0, ours), LevelFilter::Error);
        assert_eq!(at(0, wgpu), LevelFilter::Error);
        assert_eq!(at(1, ours), LevelFilter::Warn);
        assert_eq!(Levels::verbosity(2), Some(Levels::default()));
        assert_eq!(at(3, ours), LevelFilter::Debug);
        assert_eq!(at(3, wgpu), LevelFilter::Warn, "others' Debug is a flood");
        assert_eq!(at(4, pocket), LevelFilter::Trace);
        assert_eq!(at(4, tool), LevelFilter::Debug);
        assert_eq!(at(5, tool), LevelFilter::Trace);
        assert_eq!(at(5, ours), LevelFilter::Trace, "the UI too");
        assert_eq!(at(5, wgpu), LevelFilter::Warn);
        assert_eq!(Levels::verbosity(6), None);
    }

    #[test]
    fn verbosity_3_writes_debug_lines_to_the_run_s_log() {
        let dir = scratch("verbosity");
        start(Some(&dir), Levels::verbosity(3).unwrap(), false);
        log::debug!(target: "powerwhittle::app", "asked for in detail");
        assert!(read(&dir.join(LOG_FILE)).contains("asked for in detail"));
    }

    /// Run alone by the test below, in a process of its own, `PW_ECHO` set or not.
    #[test]
    #[ignore = "run by log_lines_reach_the_terminal_only_with_no_quiet"]
    fn log_a_line_for_the_terminal() {
        let echo = std::env::var_os("PW_ECHO").is_some();
        start(Some(&scratch("echo")), Levels::default(), echo);
        log::info!(target: "powerwhittle::app", "a line for the terminal");
    }

    #[test]
    fn log_lines_reach_the_terminal_only_with_no_quiet() {
        for echo in [false, true] {
            let mut test = std::process::Command::new(std::env::current_exe().unwrap());
            test.args([
                "--exact",
                "logs::tests::log_a_line_for_the_terminal",
                "--ignored",
                "--nocapture",
            ]);
            if echo {
                test.env("PW_ECHO", "1");
            } else {
                test.env_remove("PW_ECHO");
            }
            let out = test.output().unwrap();
            let terminal = String::from_utf8_lossy(&out.stderr);
            assert!(out.status.success(), "{terminal}");
            assert!(
                String::from_utf8_lossy(&out.stdout).contains("1 passed"),
                "the line was logged"
            );
            assert_eq!(
                terminal.contains("a line for the terminal"),
                echo,
                "-n {echo}: {terminal}"
            );
        }
    }

    #[test]
    fn debug_lines_reach_disk_only_in_an_error_file_once_an_error_is_logged() {
        let dir = scratch("detail");
        start(Some(&dir), Levels::default(), false);
        log::debug!(target: "powerwhittle::app", "the detail before it");
        log::trace!(target: "powerwhittle::app", "too fine to keep");
        assert!(!read(&dir.join(LOG_FILE)).contains("the detail before it"));
        assert!(detail_files(&dir).is_empty(), "nothing went wrong yet");

        log::error!(target: "powerwhittle::app", "it went wrong");
        log::error!(target: "powerwhittle::app", "and again at once");
        let files = detail_files(&dir);
        assert_eq!(files.len(), 1, "an error storm saves one file: {files:?}");
        let detail = read(&files[0]);
        assert!(detail.starts_with("Saved because an error was logged"));
        let before = detail.find("the detail before it").expect("the Debug line");
        assert!(before < detail.find("it went wrong").expect("the error"));
        assert!(!detail.contains("too fine to keep"), "Trace is never kept");
        assert!(read(&dir.join(LOG_FILE)).contains("it went wrong"));
        assert!(
            !read(&dir.join(LOG_FILE)).contains("the detail before it"),
            "still not in the run's log"
        );

        assert!(
            save_detail("a bug was reported").is_some(),
            "a report saves one"
        );
        assert_eq!(detail_files(&dir).len(), 2);
    }

    #[test]
    fn a_secret_never_reaches_a_log_a_crash_log_or_an_error_file() {
        let dir = scratch("secret");
        start(Some(&dir), Levels::default(), false);
        let token = "0123456789abcdef0123456789abcdef0123456789abcdef";
        let key = "AIzaSyTheGoogleKeyForTheTest0123456789";
        redact(token);
        redact(key);
        redact("short");
        log::info!(target: "powerwhittle::app", "calling with Bearer {token}");
        log::debug!(target: "powerwhittle::app", "key {key} loaded");
        log::error!(target: "powerwhittle::app", "refused {token} short");
        let crash = crash_text(&format!("panicked at a.rs:1:1:\n{key}"));
        let files = detail_files(&dir);
        assert_eq!(files.len(), 1);
        for text in [read(&dir.join(LOG_FILE)), recent(), read(&files[0]), crash] {
            assert!(!text.contains(token) && !text.contains(key), "{text}");
        }
        assert!(recent().contains("calling with Bearer [hidden]"));
        assert!(
            recent().contains("refused [hidden] short"),
            "too short to hide"
        );
    }

    #[test]
    fn a_crash_log_says_what_panicked_and_is_offered_once() {
        keep(
            "12:00:00.000 WARN  wgpu: something odd".into(),
            To {
                file: true,
                detail: true,
            },
        );
        let text = crash_text("panicked at src/app.rs:1:1:\nboom");
        assert!(text.contains("crashed: panicked at src/app.rs:1:1:\nboom"));
        assert!(text.contains("Backtrace:"));
        assert!(text.contains("wgpu: something odd"), "the log up to it");
        crate::system::this();
        let text = crash_text("panicked at src/app.rs:1:1:\nboom");
        let short = crate::system::this().short();
        assert!(
            text.starts_with(&format!(
                "PowerWhittle {} on {short} crashed: ",
                env!("CARGO_PKG_VERSION")
            )),
            "the system, short, where the service looks: {text}"
        );
        let system = text.find("\nSystem: ").expect("the system exactly");
        assert!(
            system > text.find("Backtrace:").unwrap() && system < text.find("\nLog:\n").unwrap(),
            "after the backtrace, so the same crash groups as one on every computer"
        );
        assert!(text.contains("\nProcessor: "));
        let dir = std::env::temp_dir().join(format!("cut-craft-crash-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join(CRASH_FILE), &text).unwrap();
        assert_eq!(take_crash(&dir).as_deref(), Some(text.as_str()));
        assert_eq!(take_crash(&dir), None, "offered once");
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn a_crash_log_names_the_job_running_and_the_step_it_was_on() {
        let job = doing_with("Calculating 3D Finishing for the test", || {
            "Dropping the tool".into()
        });
        let text = crash_text("panicked at a.rs:1:1:\nboom");
        assert!(
            text.contains(
                "Doing when it crashed:\n- Calculating 3D Finishing for the test — now: Dropping the tool\n"
            ),
            "{text}"
        );
        job.finished("done");
        assert!(
            !running()
                .iter()
                .any(|r| r.contains("3D Finishing for the test")),
            "over once finished"
        );
        {
            let _dropped = doing("Previewing for the test");
            assert!(running().iter().any(|r| r == "Previewing for the test"));
        }
        assert!(
            !running().iter().any(|r| r == "Previewing for the test"),
            "over once dropped, however it ends"
        );
    }

    #[test]
    fn a_crash_log_starts_with_the_app_s_name_old_or_new() {
        assert_eq!(
            after_app_name("PowerWhittle 0.7.10 on linux"),
            Some("0.7.10 on linux")
        );
        assert_eq!(
            after_app_name("Cut Craft 0.7.9 on linux"),
            Some("0.7.9 on linux")
        );
        assert_eq!(after_app_name("Something 1.0 on linux"), None);
    }
}
