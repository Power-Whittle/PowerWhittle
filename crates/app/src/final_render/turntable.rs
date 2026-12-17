//! The turntable on the card: one job a frame (the camera and light turned, each frame its
//! own seed), each warmed up to the same target and cleaned up the same way, so the grain
//! doesn't flicker. Each frame is written as a PNG as soon as it is done (to the folder asked
//! for, or a scratch folder when only a GIF is wanted); the GIF is made from them at the end,
//! in colours picked from frames spread through the turn. Cancel stops at once, dropping the
//! frame being made and keeping the finished ones: their PNGs stay, and the GIF is made of them.

use super::{Card, Failure, Job, run};
use powerwhittle_final_render::gif::{Palette, write};
use powerwhittle_final_render::picture::Picture;
use powerwhittle_final_render::turntable::{frame_name, gif_delay, sampled};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

/// Where a turntable says how it is getting on: given a change, it makes it to the progress.
pub type Tell<'a> = &'a dyn Fn(&dyn Fn(&mut Progress));

/// Frames the GIF's colours are picked from, at most.
const PALETTE_FRAMES: usize = 8;

/// Where a turntable goes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Output {
    /// The GIF, if one is wanted.
    pub gif: Option<PathBuf>,
    /// The folder for the PNG frames, if they are wanted.
    pub frames: Option<PathBuf>,
    /// The frames' names start with this: `stem_0001.png`.
    pub stem: String,
    pub fps: u32,
}

/// What a turntable left.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Saved {
    /// Frames finished and kept, of how many.
    pub kept: usize,
    pub count: usize,
    pub cancelled: bool,
    /// A frame hit the most samples before it was clean.
    pub unfinished: bool,
    pub gif: Option<PathBuf>,
    pub frames: Option<PathBuf>,
}

/// Why a turntable could not be saved.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Problem {
    /// A frame could not be made on the card.
    Card(Failure),
    /// A file or folder could not be written or read back: what, and why.
    File(String),
}

impl From<String> for Problem {
    fn from(error: String) -> Self {
        Self::File(error)
    }
}

/// Where a turntable is.
#[derive(Clone, Debug, Default)]
pub struct Progress {
    /// Frames finished, of how many.
    pub finished: usize,
    pub count: usize,
    /// How far the frame being made is, 0 to 1.
    pub part: f32,
    /// Making the GIF from the frames.
    pub gif: bool,
    /// Done: what it left, or why it failed.
    pub over: Option<Result<Saved, Problem>>,
}

impl Progress {
    /// How far the whole turntable is, 0 to 1.
    #[expect(clippy::cast_precision_loss, reason = "frame counts")]
    pub fn share(&self) -> f32 {
        if self.count == 0 {
            return 0.0;
        }
        ((self.finished as f32 + self.part) / self.count as f32).min(1.0)
    }
}

/// A turntable being made, on a thread of its own.
pub struct Turntable {
    state: Arc<Mutex<Progress>>,
    cancel: Arc<AtomicBool>,
}

impl Turntable {
    /// Starts making a frame of each of `jobs` on `card`, written as `output` says.
    pub fn start(card: Card, jobs: Vec<Job>, output: Output) -> Self {
        let count = jobs.len();
        let state = Arc::new(Mutex::new(Progress {
            count,
            ..Progress::default()
        }));
        let cancel = Arc::new(AtomicBool::new(false));
        let (told, cancelling) = (Arc::clone(&state), Arc::clone(&cancel));
        let thread = powerwhittle_core::work::background("final rendering turntable", move || {
            let doing = powerwhittle_bug_report::logs::doing(&format!(
                "Final Rendering turntable, {count} frames of {} x {}",
                jobs.first().map_or(0, |j| j.width),
                jobs.first().map_or(0, |j| j.height),
            ));
            let tell = |change: &dyn Fn(&mut Progress)| {
                if let Ok(mut s) = told.lock() {
                    change(&mut s);
                }
            };
            let never = AtomicBool::new(false);
            let make =
                |i: usize, report: &dyn Fn(f32)| run(&card, &jobs[i], &never, &cancelling, report);
            let out = spin(count, make, &cancelling, &output, &tell);
            match &out {
                Ok(saved) if saved.cancelled => {
                    doing.finished(&format!("cancelled, {} frames kept", saved.kept));
                }
                Ok(_) => doing.finished("done"),
                Err(e) => doing.failed(&format!("{e:?}")),
            }
            tell(&|s| s.over = Some(out.clone()));
        });
        if let Err(e) = thread {
            log::error!("Final Rendering's turntable could not start: {e}");
            if let Ok(mut s) = state.lock() {
                s.over = Some(Err(Problem::Card(Failure::Lost(e.to_string()))));
            }
        }
        Self { state, cancel }
    }

    /// One of `count` frames that never starts: for tests of the window round it, with no card.
    #[cfg(test)]
    pub fn waiting(count: usize) -> Self {
        Self {
            state: Arc::new(Mutex::new(Progress {
                count,
                ..Progress::default()
            })),
            cancel: Arc::new(AtomicBool::new(false)),
        }
    }

    /// Where it is now.
    pub fn progress(&self) -> Progress {
        self.state
            .lock()
            .map_or_else(|e| e.into_inner().clone(), |s| s.clone())
    }

    /// Stops now: the frame being made is dropped, the finished ones kept.
    pub fn cancel(&self) {
        self.cancel.store(true, Ordering::Relaxed);
    }
}

impl Drop for Turntable {
    fn drop(&mut self) {
        self.cancel();
    }
}

/// Makes `count` frames with `make` (frame number, and where to say how far it is; `None`
/// when cancelled), writing each as it comes, then the GIF. Stops early when `cancel` is set,
/// keeping what is finished.
///
/// # Errors
/// A frame could not be made, or a file could not be written.
pub fn spin(
    count: usize,
    mut make: impl FnMut(usize, &dyn Fn(f32)) -> Result<Option<Picture>, Failure>,
    cancel: &AtomicBool,
    output: &Output,
    tell: Tell<'_>,
) -> Result<Saved, Problem> {
    let scratch = output.frames.is_none().then(scratch_folder);
    let folder = output
        .frames
        .clone()
        .or_else(|| scratch.clone())
        .ok_or_else(|| Problem::File("no folder for the frames".into()))?;
    std::fs::create_dir_all(&folder).map_err(|e| format!("{}: {e}", folder.display()))?;
    let result = frames_then_gif(count, &mut make, cancel, output, &folder, tell);
    if let Some(scratch) = scratch
        && let Err(e) = std::fs::remove_dir_all(&scratch)
    {
        log::warn!(
            "the turntable's scratch folder {} stays: {e}",
            scratch.display()
        );
    }
    result
}

fn frames_then_gif(
    count: usize,
    make: &mut impl FnMut(usize, &dyn Fn(f32)) -> Result<Option<Picture>, Failure>,
    cancel: &AtomicBool,
    output: &Output,
    folder: &Path,
    tell: Tell<'_>,
) -> Result<Saved, Problem> {
    let mut saved = Saved {
        kept: 0,
        count,
        cancelled: false,
        unfinished: false,
        gif: None,
        frames: output.frames.clone(),
    };
    let mut size = None;
    for i in 0..count {
        if cancel.load(Ordering::Relaxed) {
            saved.cancelled = true;
            break;
        }
        let report = |part: f32| tell(&|s| s.part = part);
        let Some(picture) = make(i, &report).map_err(Problem::Card)? else {
            saved.cancelled = true;
            break;
        };
        let path = folder.join(frame_name(&output.stem, i));
        std::fs::write(&path, picture.png()?).map_err(|e| format!("{}: {e}", path.display()))?;
        saved.unfinished |= picture.unfinished;
        size = Some((picture.width, picture.height));
        saved.kept = i + 1;
        tell(&|s| (s.finished, s.part) = (i + 1, 0.0));
    }
    if let (Some(gif), Some(size)) = (&output.gif, size) {
        tell(&|s| s.gif = true);
        let read = |i: usize| {
            let path = folder.join(frame_name(&output.stem, i));
            let bytes = std::fs::read(&path).map_err(|e| format!("{}: {e}", path.display()))?;
            Picture::from_png(&bytes)
        };
        let picked = (sampled(saved.kept, PALETTE_FRAMES).into_iter())
            .map(read)
            .collect::<Result<Vec<_>, _>>()?;
        let palette = Palette::of(&picked.iter().collect::<Vec<_>>());
        drop(picked);
        let file = std::fs::File::create(gif).map_err(|e| format!("{}: {e}", gif.display()))?;
        let out = std::io::BufWriter::new(file);
        write(
            out,
            size,
            &palette,
            (0..saved.kept).map(read),
            gif_delay(output.fps),
        )
        .map_err(|e| format!("{}: {e}", gif.display()))?;
        saved.gif = Some(gif.clone());
    }
    Ok(saved)
}

/// A new folder for frames only the GIF needs, removed once it is made.
fn scratch_folder() -> PathBuf {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_nanos());
    std::env::temp_dir().join(format!(
        "powerwhittle-turntable-{}-{nanos}",
        std::process::id()
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn solid(shade: u8) -> Picture {
        Picture {
            width: 6,
            height: 4,
            rgba: [shade, 100, 255 - shade, 255].repeat(24),
            unfinished: false,
        }
    }

    fn folder(name: &str) -> PathBuf {
        let dir =
            std::env::temp_dir().join(format!("pw-turntable-test-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        dir
    }

    fn gif_frames(path: &Path) -> usize {
        let mut decoder = gif::DecodeOptions::new()
            .read_info(std::fs::File::open(path).unwrap())
            .unwrap();
        let mut n = 0;
        while decoder.read_next_frame().unwrap().is_some() {
            n += 1;
        }
        n
    }

    #[test]
    fn every_frame_is_written_in_order_then_the_gif_of_them_all() {
        let dir = folder("all");
        let output = Output {
            gif: Some(dir.join("turn.gif")),
            frames: Some(dir.join("frames")),
            stem: "turn".into(),
            fps: 15,
        };
        std::fs::create_dir_all(&dir).unwrap();
        let cancel = AtomicBool::new(false);
        let saved = spin(
            5,
            |i, _| Ok(Some(solid(u8::try_from(i * 40).unwrap()))),
            &cancel,
            &output,
            &|_| {},
        )
        .unwrap();
        assert_eq!((saved.kept, saved.count, saved.cancelled), (5, 5, false));
        let mut names: Vec<String> = std::fs::read_dir(dir.join("frames"))
            .unwrap()
            .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
            .collect();
        names.sort();
        assert_eq!(
            names,
            [
                "turn_0001.png",
                "turn_0002.png",
                "turn_0003.png",
                "turn_0004.png",
                "turn_0005.png"
            ]
        );
        assert_eq!(gif_frames(&dir.join("turn.gif")), 5);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn cancel_keeps_the_finished_frames_and_makes_the_gif_of_them() {
        let dir = folder("cancel");
        std::fs::create_dir_all(&dir).unwrap();
        let output = Output {
            gif: Some(dir.join("turn.gif")),
            frames: Some(dir.join("frames")),
            stem: "turn".into(),
            fps: 15,
        };
        let cancel = AtomicBool::new(false);
        let saved = spin(
            8,
            |i, _| {
                if i == 2 {
                    // cancelled while the third frame was being made
                    cancel.store(true, Ordering::Relaxed);
                    return Ok(None);
                }
                Ok(Some(solid(10)))
            },
            &cancel,
            &output,
            &|_| {},
        )
        .unwrap();
        assert_eq!((saved.kept, saved.count, saved.cancelled), (2, 8, true));
        assert_eq!(std::fs::read_dir(dir.join("frames")).unwrap().count(), 2);
        assert_eq!(gif_frames(&dir.join("turn.gif")), 2);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_gif_alone_leaves_no_frames_behind() {
        let dir = folder("gif-only");
        std::fs::create_dir_all(&dir).unwrap();
        let output = Output {
            gif: Some(dir.join("turn.gif")),
            frames: None,
            stem: "turn".into(),
            fps: 15,
        };
        let cancel = AtomicBool::new(false);
        let seen = Mutex::new(vec![]);
        let saved = spin(
            3,
            |_, report| {
                report(0.5);
                Ok(Some(solid(10)))
            },
            &cancel,
            &output,
            &|change| {
                let mut p = Progress {
                    count: 3,
                    ..Progress::default()
                };
                change(&mut p);
                seen.lock().unwrap().push((p.finished, p.part));
            },
        )
        .unwrap();
        assert_eq!(saved.frames, None);
        assert_eq!(gif_frames(&dir.join("turn.gif")), 3);
        let left: Vec<_> = std::fs::read_dir(&dir).unwrap().collect();
        assert_eq!(left.len(), 1, "only the GIF: {left:?}");
        // the frames finished, and how far the one being made is, are told as they come
        let seen = seen.into_inner().unwrap();
        assert!(
            seen.contains(&(0, 0.5)) && seen.contains(&(3, 0.0)),
            "{seen:?}"
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_frame_that_fails_stops_the_turntable_and_says_why() {
        let dir = folder("fails");
        let output = Output {
            gif: None,
            frames: Some(dir.clone()),
            stem: "turn".into(),
            fps: 24,
        };
        let cancel = AtomicBool::new(false);
        let got = spin(
            3,
            |_, _| Err(Failure::Lost("the card stopped".into())),
            &cancel,
            &output,
            &|_| {},
        );
        assert_eq!(
            got.unwrap_err(),
            Problem::Card(Failure::Lost("the card stopped".into()))
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn the_share_done_counts_finished_frames_and_the_one_being_made() {
        let p = Progress {
            finished: 3,
            count: 10,
            part: 0.5,
            ..Progress::default()
        };
        assert!((p.share() - 0.35).abs() < 1e-6);
    }
}
