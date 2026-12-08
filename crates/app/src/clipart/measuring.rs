//! Measuring files for the shape ticks (Wide, Tall, Square, Fits my material), apart from
//! drawing previews: on a few threads of their own, so the tiles on screen are drawn first
//! and the app stays quick while a big library is measured the first time. Each size is
//! kept in the Library's index, so a file is measured once.

use super::preview::{self, Turn};
use std::collections::{HashSet, VecDeque};
use std::path::{Path, PathBuf};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Arc, Condvar, Mutex};

/// A file to measure: a model (by how its preview is turned), or a picture.
struct Job {
    file: PathBuf,
    model: bool,
    turn: Turn,
}

/// What is waiting to be measured, for the threads to take.
#[derive(Default)]
struct Queue {
    jobs: Mutex<VecDeque<Job>>,
    ready: Condvar,
}

/// The files asked to be measured, and the threads measuring them.
pub(super) struct Measuring {
    asked: HashSet<PathBuf>,
    queue: Arc<Queue>,
    send: Sender<(PathBuf, Option<[f64; 3]>)>,
    done: Receiver<(PathBuf, Option<[f64; 3]>)>,
    /// Measured (or failed) since asked: `asked` less these is what is left.
    finished: usize,
    workers: usize,
    threads: usize,
}

impl Default for Measuring {
    fn default() -> Self {
        // no more than may read models at once (pictures, read only for their size, are quick)
        let threads = super::limits::AT_ONCE
            .min(powerwhittle_core::work::cores())
            .max(1);
        let (send, done) = channel();
        Self {
            asked: HashSet::new(),
            queue: Arc::default(),
            send,
            done,
            finished: 0,
            workers: 0,
            threads,
        }
    }
}

impl Measuring {
    /// Asks for `file` to be measured (once this run): a model as its preview is `turn`ed,
    /// else a picture by its pixels.
    pub fn ask(&mut self, file: &Path, model: bool, turn: Turn) {
        if !self.asked.insert(file.to_path_buf()) {
            return;
        }
        let job = Job {
            file: file.to_path_buf(),
            model,
            turn,
        };
        (self.queue.jobs.lock().expect("no worker panics holding it")).push_back(job);
        self.queue.ready.notify_one();
        if self.workers < self.threads {
            let (queue, send) = (self.queue.clone(), self.send.clone());
            if powerwhittle_core::work::background("library measuring", move || {
                work(&queue, &send);
            })
            .is_ok()
            {
                self.workers += 1;
            }
        }
    }

    /// The sizes found since last taken: across, up, deep as each preview shows it.
    pub fn take(&mut self) -> Vec<(PathBuf, [f64; 3])> {
        let done: Vec<_> = self.done.try_iter().collect();
        self.finished += done.len();
        done.into_iter()
            .filter_map(|(file, size)| Some((file, size?)))
            .collect()
    }

    /// How many files asked for are still being measured.
    pub fn left(&self) -> usize {
        self.asked.len().saturating_sub(self.finished)
    }
}

/// Measures jobs from `queue` until the app ends, sending each size (or `None`) on `send`.
fn work(queue: &Queue, send: &Sender<(PathBuf, Option<[f64; 3]>)>) {
    // the Library's work gives way to everything else
    powerwhittle_priority::lower_this_thread();
    loop {
        let job = {
            let Ok(mut jobs) = queue.jobs.lock() else {
                return;
            };
            loop {
                if let Some(job) = jobs.pop_front() {
                    break job;
                }
                let Ok(waited) = queue.ready.wait(jobs) else {
                    return;
                };
                jobs = waited;
            }
        };
        // a model is read whole: in turn with the previews
        let size = if job.model {
            super::limits::in_turn(|| measured(&job))
        } else {
            measured(&job)
        };
        if send.send((job.file, size)).is_err() {
            return;
        }
    }
}

/// `job`'s size, turned as its preview is; `None` if it can't be read.
fn measured(job: &Job) -> Option<[f64; 3]> {
    let [w, h, d] = if job.model {
        preview::measure(&job.file, job.turn.over).ok()?
    } else {
        let (w, h) = image::image_dimensions(&job.file).ok()?;
        [f64::from(w), f64::from(h), 0.0]
    };
    Some(if job.turn.quarters % 2 == 1 {
        [h, w, d]
    } else {
        [w, h, d]
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{Duration, Instant};

    /// Files are measured on threads of their own, once each, turned as their previews are.
    #[test]
    fn measured_apart_from_the_previews_once_each() {
        let dir = std::env::temp_dir().join(format!("pw-measuring-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let (wide, turned) = (dir.join("wide.png"), dir.join("turned.png"));
        image::RgbImage::new(40, 10).save(&wide).unwrap();
        image::RgbImage::new(40, 10).save(&turned).unwrap();
        let mut measuring = Measuring::default();
        measuring.ask(&wide, false, Turn::default());
        measuring.ask(&wide, false, Turn::default());
        measuring.ask(&turned, false, Turn::default().turned(1));
        assert_eq!(measuring.left(), 2, "asked twice, measured once");
        let mut found = Vec::new();
        let started = Instant::now();
        while measuring.left() > 0 && started.elapsed() < Duration::from_secs(10) {
            found.extend(measuring.take());
            std::thread::sleep(Duration::from_millis(5));
        }
        found.sort_by(|a, b| a.0.cmp(&b.0));
        assert_eq!(
            found,
            [(turned, [10.0, 40.0, 0.0]), (wide, [40.0, 10.0, 0.0])]
        );
        let _ = std::fs::remove_dir_all(&dir);
    }
}
