//! Each file's picture vector, by its contents: what search by meaning compares the words
//! searched for with. Kept in one file in the settings folder, in a plain binary form (a
//! JSON list of 768 numbers per file would be three times the size).

use super::super::index::Fingerprint;
use std::collections::HashMap;
use std::path::PathBuf;
use std::time::{Duration, Instant};

/// How long vectors taken in are kept unsaved, so a run of pictures isn't saved after each.
const SAVE_EVERY: Duration = Duration::from_secs(10);
/// The file's first bytes, so another file is never read as vectors.
const MAGIC: &[u8; 8] = b"PWVECT01";

/// The vectors, and where they are kept.
#[derive(Default)]
pub struct Vectors {
    by_contents: HashMap<String, Vec<f32>>,
    /// Where they are kept; `None` keeps them only for this run.
    store: Option<PathBuf>,
    /// Since when some taken in haven't been saved.
    unsaved: Option<Instant>,
}

impl Vectors {
    /// The vectors kept at `store` (none if there are none, or the file can't be read).
    pub fn load(store: Option<PathBuf>) -> Self {
        let by_contents = (store.as_deref())
            .and_then(|s| std::fs::read(s).ok())
            .and_then(|b| read(&b))
            .unwrap_or_default();
        Self {
            by_contents,
            store,
            unsaved: None,
        }
    }

    /// The picture vector of the file `fingerprint` stands for.
    pub fn get(&self, fingerprint: &Fingerprint) -> Option<&Vec<f32>> {
        self.by_contents.get(fingerprint.as_str())
    }

    pub fn insert(&mut self, fingerprint: &Fingerprint, vector: Vec<f32>) {
        self.by_contents
            .insert(fingerprint.as_str().to_owned(), vector);
        self.unsaved.get_or_insert_with(Instant::now);
    }

    pub fn remove(&mut self, fingerprint: &Fingerprint) {
        if self.by_contents.remove(fingerprint.as_str()).is_some() {
            self.unsaved.get_or_insert_with(Instant::now);
        }
    }

    /// Saves those taken in, once they have waited [`SAVE_EVERY`]. Vectors that can't be
    /// saved are worked out again next run: nothing is lost.
    pub fn save_now_and_then(&mut self) {
        if self.unsaved.is_some_and(|t| t.elapsed() >= SAVE_EVERY) {
            self.save();
        }
    }

    /// Saves them now.
    pub fn save(&mut self) {
        self.unsaved = None;
        if let Some(store) = &self.store {
            let _ = powerwhittle_core::file::write_atomic(store, &write(&self.by_contents));
        }
    }
}

/// The vectors as kept: [`MAGIC`], then for each a name length (u16), the name, a count
/// (u32) and that many numbers (f32), all little-endian.
fn write(vectors: &HashMap<String, Vec<f32>>) -> Vec<u8> {
    let mut out = MAGIC.to_vec();
    let mut names: Vec<&String> = vectors.keys().collect();
    names.sort();
    for name in names {
        let (Ok(length), Ok(count)) = (
            u16::try_from(name.len()),
            u32::try_from(vectors[name].len()),
        ) else {
            continue;
        };
        out.extend(length.to_le_bytes());
        out.extend(name.as_bytes());
        out.extend(count.to_le_bytes());
        for x in &vectors[name] {
            out.extend(x.to_le_bytes());
        }
    }
    out
}

/// Reads what [`write`] wrote; `None` when it isn't that.
fn read(bytes: &[u8]) -> Option<HashMap<String, Vec<f32>>> {
    let mut rest = bytes.strip_prefix(MAGIC.as_slice())?;
    let mut take = |n: usize| -> Option<&[u8]> {
        let (head, tail) = rest.split_at_checked(n)?;
        rest = tail;
        Some(head)
    };
    let mut vectors = HashMap::new();
    while let Some(length) = take(2) {
        let length = usize::from(u16::from_le_bytes(length.try_into().ok()?));
        let name = String::from_utf8(take(length)?.to_vec()).ok()?;
        let count = u32::from_le_bytes(take(4)?.try_into().ok()?) as usize;
        let numbers = take(count.checked_mul(4)?)?;
        let vector = (numbers.as_chunks::<4>().0.iter())
            .map(|b| f32::from_le_bytes(*b))
            .collect();
        vectors.insert(name, vector);
    }
    Some(vectors)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn vectors_are_read_back_as_written() {
        let mut v = HashMap::new();
        v.insert("1234:abcd".to_owned(), vec![0.5, -0.25, 1.0]);
        v.insert("99:ff".to_owned(), vec![]);
        assert_eq!(read(&write(&v)), Some(v));
        assert_eq!(read(b"not vectors"), None);
        let mut cut = write(&HashMap::from([("a".to_owned(), vec![1.0, 2.0])]));
        cut.pop();
        assert_eq!(read(&cut), None);
    }
}
