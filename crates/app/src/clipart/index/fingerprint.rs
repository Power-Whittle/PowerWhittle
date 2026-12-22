//! A file known by its contents: its size and a hash of three pieces of it (start, middle,
//! end), so a file renamed, moved or reached through another mount is still known, without
//! reading the whole of a 700 MB model. Made on a thread of its own, one file at a time, so
//! reading a slow share never holds up the tab.

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::HashSet;
use std::io::{Read as _, Seek as _, SeekFrom};
use std::path::{Path, PathBuf};
use std::sync::mpsc;

/// How much of each of the three pieces is read.
const PIECE: u64 = 64 * 1024;

/// A file's contents, in short: its size and the start of a hash of its three pieces.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Fingerprint(String);

impl Fingerprint {
    /// As written down.
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// The size of the file it was made from.
    pub fn size(&self) -> Option<u64> {
        self.0.split_once('-')?.0.parse().ok()
    }
}

/// What a file looked like when it was last fingerprinted: when it changes, the file is
/// fingerprinted again.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Seen {
    pub size: u64,
    /// When it was last changed, in nanoseconds since 1970.
    pub modified: u64,
}

/// What `path` looks like now (a model in a set archive: as its archive does); `None` if it
/// can't be read.
pub fn seen(path: &Path) -> Option<Seen> {
    if let Some((zip, _)) = crate::clipart::archive::member_of(path) {
        return seen(&zip);
    }
    let meta = std::fs::metadata(path).ok()?;
    let modified = meta
        .modified()
        .ok()?
        .duration_since(std::time::UNIX_EPOCH)
        .ok()?;
    Some(Seen {
        size: meta.len(),
        modified: u64::try_from(modified.as_nanos()).unwrap_or(u64::MAX),
    })
}

/// `path`'s fingerprint, from its size and its first, middle and last [`PIECE`] (the whole
/// of a file smaller than three of them). A model in a set archive is known by the
/// archive's fingerprint and its path in it, with its own size.
pub fn of(path: &Path) -> std::io::Result<Fingerprint> {
    if let Some((zip, member)) = crate::clipart::archive::member_of(path) {
        let archive = of(&zip)?;
        let size = crate::clipart::archive::member_size(&zip, &member)?;
        let digest = Sha256::new()
            .chain_update(archive.as_str().as_bytes())
            .chain_update([0])
            .chain_update(member.as_bytes())
            .finalize();
        return Ok(Fingerprint(format!("{size}-{}", hex(&digest[..8]))));
    }
    let mut file = std::fs::File::open(path)?;
    let size = file.metadata()?.len();
    let mut hash = Sha256::new();
    hash.update(size.to_le_bytes());
    if size <= 3 * PIECE {
        let mut all = Vec::new();
        file.read_to_end(&mut all)?;
        hash.update(&all);
    } else {
        let mut piece = vec![0; usize::try_from(PIECE).unwrap_or(usize::MAX)];
        for at in [0, size / 2 - PIECE / 2, size - PIECE] {
            file.seek(SeekFrom::Start(at))?;
            file.read_exact(&mut piece)?;
            hash.update(&piece);
        }
    }
    let digest = hash.finalize();
    Ok(Fingerprint(format!("{size}-{}", hex(&digest[..8]))))
}

/// `bytes` in hexadecimal.
fn hex(bytes: &[u8]) -> String {
    bytes.iter().fold(String::new(), |mut hex, b| {
        use std::fmt::Write as _;
        let _ = write!(hex, "{b:02x}");
        hex
    })
}

/// A file fingerprinted: where, what it looked like, its fingerprint (`None`: it couldn't
/// be read), and what the quick check found wrong with it.
pub type Done = (PathBuf, Seen, Option<Fingerprint>, Option<super::Damage>);

/// The way to the fingerprinting thread: files to fingerprint in, files done out.
type Work = (mpsc::Sender<(PathBuf, Seen)>, mpsc::Receiver<Done>);

/// Fingerprints files on a thread of its own, started the first time one is asked for.
#[derive(Default)]
pub struct Fingerprinter {
    work: Option<Work>,
    /// Asked for and not done yet, so none is asked for twice.
    waiting: HashSet<PathBuf>,
}

impl Fingerprinter {
    /// Fingerprints `files` in the background; `ctx`, if any, is woken as each is done.
    pub fn ask(&mut self, ctx: Option<&egui::Context>, files: Vec<(PathBuf, Seen)>) {
        let files: Vec<_> = (files.into_iter())
            .filter(|(f, _)| !self.waiting.contains(f))
            .collect();
        if files.is_empty() {
            return;
        }
        if self.work.is_none() {
            self.work = start(ctx.cloned());
        }
        let Some((send, _)) = &self.work else {
            return;
        };
        for (file, seen) in files {
            if send.send((file.clone(), seen)).is_ok() {
                self.waiting.insert(file);
            }
        }
    }

    /// The files fingerprinted since last asked.
    pub fn done(&mut self) -> Vec<Done> {
        let Some((_, receive)) = &self.work else {
            return vec![];
        };
        let done: Vec<Done> = receive.try_iter().collect();
        for (file, ..) in &done {
            self.waiting.remove(file);
        }
        done
    }

    /// Whether files are still being fingerprinted.
    pub fn busy(&self) -> bool {
        !self.waiting.is_empty()
    }

    /// Waits until every file asked for is fingerprinted, and gives them.
    #[cfg(test)]
    pub fn wait(&mut self) -> Vec<Done> {
        let mut all = vec![];
        while self.busy() {
            all.extend(self.done());
            std::thread::yield_now();
        }
        all
    }
}

fn start(ctx: Option<egui::Context>) -> Option<Work> {
    let (ask, asked) = mpsc::channel::<(PathBuf, Seen)>();
    let (send, done) = mpsc::channel();
    std::thread::Builder::new()
        .name("library fingerprints".into())
        .spawn(move || {
            // the Library's work gives way to everything else
            powerwhittle_priority::lower_this_thread();
            for (file, seen) in asked {
                // reading files takes its turn with the Library's other file work
                let (fingerprint, damage) = crate::clipart::limits::in_turn(|| {
                    let fingerprint = of(&file).ok();
                    let damage = (fingerprint.is_some())
                        .then(|| super::health::quick(&file))
                        .flatten();
                    (fingerprint, damage)
                });
                if send.send((file, seen, fingerprint, damage)).is_err() {
                    break;
                }
                if let Some(ctx) = &ctx {
                    ctx.request_repaint();
                }
            }
        })
        .ok()?;
    Some((ask, done))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn folder(name: &str) -> PathBuf {
        let dir =
            std::env::temp_dir().join(format!("pw-fingerprint-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    /// The same contents give the same fingerprint wherever and whatever the file is called;
    /// a change in any of the three pieces, or in the size, gives another.
    #[test]
    fn known_by_contents() {
        let dir = folder("contents");
        let big: Vec<u8> = (0..1_000_000u32).map(|i| (i % 251) as u8).collect();
        let (a, b) = (dir.join("eagle.stl"), dir.join("moved/renamed.stl"));
        std::fs::write(&a, &big).unwrap();
        std::fs::create_dir_all(b.parent().unwrap()).unwrap();
        std::fs::write(&b, &big).unwrap();
        assert_eq!(of(&a).unwrap(), of(&b).unwrap());
        for at in [10, big.len() / 2, big.len() - 10] {
            let mut changed = big.clone();
            changed[at] ^= 1;
            std::fs::write(&b, &changed).unwrap();
            assert_ne!(of(&a).unwrap(), of(&b).unwrap(), "changed at {at}");
        }
        std::fs::write(&b, &big[..big.len() - 1]).unwrap();
        assert_ne!(of(&a).unwrap(), of(&b).unwrap());
        // a small file is read whole
        std::fs::write(&a, b"solid a").unwrap();
        std::fs::write(&b, b"solid b").unwrap();
        assert_ne!(of(&a).unwrap(), of(&b).unwrap());
        assert!(of(&dir.join("gone.stl")).is_err());
        std::fs::remove_dir_all(dir).unwrap();
    }

    /// Files are fingerprinted in the background, each once however often asked for; one
    /// that can't be read comes back without a fingerprint.
    #[test]
    fn in_the_background() {
        let dir = folder("background");
        let a = dir.join("a.svg");
        std::fs::write(&a, b"<svg/>").unwrap();
        let seen_a = seen(&a).unwrap();
        let gone = dir.join("gone.svg");
        let mut work = Fingerprinter::default();
        let gone_seen = Seen {
            size: 1,
            modified: 1,
        };
        work.ask(None, vec![(a.clone(), seen_a), (gone.clone(), gone_seen)]);
        work.ask(None, vec![(a.clone(), seen_a)]);
        let mut done = work.wait();
        done.sort_by(|x, y| x.0.cmp(&y.0));
        assert_eq!(
            done,
            [
                (a.clone(), seen_a, Some(of(&a).unwrap()), None),
                (gone, gone_seen, None, None)
            ]
        );
        assert!(!work.busy());
        std::fs::remove_dir_all(dir).unwrap();
    }
}
