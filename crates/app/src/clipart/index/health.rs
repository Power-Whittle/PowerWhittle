//! Whether a Library file is damaged: a quick check of every file as it is indexed (its
//! size and header only), and a thorough one, asked for from its menu, that reads it all.

use serde::{Deserialize, Serialize};
use std::io::{Read as _, Seek as _, SeekFrom};
use std::path::Path;

/// What is wrong with a damaged file.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Damage {
    /// It holds nothing.
    Empty,
    /// A binary STL shorter (or longer) than its triangle count says: cut off while
    /// downloading or copying.
    CutShort,
    /// An STL with no triangles in it.
    NoTriangles,
    /// A text STL that stops before its `endsolid`.
    NoEnd,
    /// It can't be opened or read.
    Unreadable,
    /// A picture whose header won't read.
    BadPicture,
    /// A model with points that aren't numbers, or are endlessly far away.
    BadNumbers,
}

impl Damage {
    /// The Fluent key of what is wrong and how to put it right.
    pub fn key(self) -> &'static str {
        match self {
            Self::Empty => "clipart-damage-empty",
            Self::CutShort => "clipart-damage-cut-short",
            Self::NoTriangles => "clipart-damage-no-triangles",
            Self::NoEnd => "clipart-damage-no-end",
            Self::Unreadable => "clipart-damage-unreadable",
            Self::BadPicture => "clipart-damage-bad-picture",
            Self::BadNumbers => "clipart-damage-bad-numbers",
        }
    }
}

/// The extensions of the pictures whose header is read.
const PICTURES: [&str; 8] = ["png", "jpg", "jpeg", "gif", "bmp", "tif", "tiff", "webp"];

/// What is wrong with `path`, from its size and the start and end of it; `None` if
/// nothing shows.
pub fn quick(path: &Path) -> Option<Damage> {
    // a model in a set archive is the archive's: whether it can be found in it
    if crate::clipart::archive::is_member(path) {
        let read = crate::clipart::archive::split(path)
            .and_then(|(zip, member)| crate::clipart::archive::member_size(&zip, &member).ok());
        return match read {
            None => Some(Damage::Unreadable),
            Some(0) => Some(Damage::Empty),
            Some(_) => None,
        };
    }
    let Ok(mut file) = std::fs::File::open(path) else {
        return Some(Damage::Unreadable);
    };
    let Ok(size) = file.metadata().map(|m| m.len()) else {
        return Some(Damage::Unreadable);
    };
    if size == 0 {
        return Some(Damage::Empty);
    }
    let extension = super::super::preview::extension(path);
    if extension == "stl" {
        return stl(&mut file, size);
    }
    if PICTURES.contains(&extension.as_str()) {
        let reads = image::ImageReader::open(path)
            .ok()
            .and_then(|r| r.with_guessed_format().ok())
            .is_some_and(|r| r.into_dimensions().is_ok());
        return (!reads).then_some(Damage::BadPicture);
    }
    None
}

/// What is wrong with an STL `size` bytes long, from its header and its end.
fn stl(file: &mut std::fs::File, size: u64) -> Option<Damage> {
    let mut head = [0u8; 84];
    let got = read_up_to(file, &mut head)?;
    let text = head[..got].trim_ascii_start().starts_with(b"solid");
    if got == 84 {
        let triangles = u64::from(u32::from_le_bytes([head[80], head[81], head[82], head[83]]));
        if 84 + 50 * triangles == size {
            return (triangles == 0).then_some(Damage::NoTriangles);
        }
    }
    if !text {
        return Some(Damage::CutShort);
    }
    // a text STL ends with "endsolid", give or take a name and blank lines after it
    let tail = size.min(1024);
    file.seek(SeekFrom::Start(size - tail)).ok()?;
    let mut end = Vec::new();
    file.take(tail).read_to_end(&mut end).ok()?;
    let ended = end.windows(8).any(|w| w.eq_ignore_ascii_case(b"endsolid"));
    if !ended {
        return Some(Damage::NoEnd);
    }
    let all_text = head[..got].is_ascii();
    (all_text && !contains(file, b"facet")).then_some(Damage::NoTriangles)
}

/// Reads into `buffer` as much as there is, up to its length.
fn read_up_to(file: &mut std::fs::File, buffer: &mut [u8]) -> Option<usize> {
    let mut got = 0;
    while got < buffer.len() {
        match file.read(&mut buffer[got..]) {
            Ok(0) => break,
            Ok(n) => got += n,
            Err(_) => return None,
        }
    }
    Some(got)
}

/// Whether the first megabyte of `file` has `word` in it.
fn contains(file: &mut std::fs::File, word: &[u8]) -> bool {
    let mut start = Vec::new();
    file.seek(SeekFrom::Start(0)).is_ok()
        && file.take(1 << 20).read_to_end(&mut start).is_ok()
        && start
            .windows(word.len())
            .any(|w| w.eq_ignore_ascii_case(word))
}

/// What a thorough check found: what is wrong, if anything, and how many edges of the
/// model's triangles have no triangle on their other side (a relief with no back has
/// many, and is fine).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Checked {
    pub damage: Option<Damage>,
    pub triangles: u64,
    pub open_edges: u64,
}

/// Reads all of `path`: the quick check, then for an STL every point (each must be a
/// number, not endlessly far) and every edge (counted when only one triangle has it).
pub fn thorough(path: &Path) -> Checked {
    let quick = quick(path);
    // a set archive is checked as one file: all of it read, each file in it against its
    // checksum
    if let Some((zip, _)) = crate::clipart::archive::split(path) {
        let whole = quick.is_none() && crate::clipart::archive::whole(&zip);
        return Checked {
            damage: quick.or((!whole).then_some(Damage::Unreadable)),
            triangles: 0,
            open_edges: 0,
        };
    }
    let mut checked = Checked {
        damage: quick,
        triangles: 0,
        open_edges: 0,
    };
    if quick.is_some() || super::super::preview::extension(path) != "stl" {
        return checked;
    }
    let Ok(bytes) = std::fs::read(path) else {
        checked.damage = Some(Damage::Unreadable);
        return checked;
    };
    let triangles = triangles(&bytes);
    checked.triangles = triangles.len() as u64;
    if triangles.iter().flatten().flatten().any(|c| !c.is_finite()) {
        checked.damage = Some(Damage::BadNumbers);
        return checked;
    }
    checked.open_edges = open_edges(&triangles);
    checked
}

/// The triangles of a binary or text STL, as their three corners.
fn triangles(bytes: &[u8]) -> Vec<[[f32; 3]; 3]> {
    let count = bytes
        .get(80..84)
        .map(|b| u32::from_le_bytes([b[0], b[1], b[2], b[3]]) as usize);
    if let Some(count) = count
        && bytes.len() == 84 + 50 * count
    {
        return (bytes[84..].as_chunks::<50>().0.iter())
            .map(|t| {
                let f = |i: usize| f32::from_le_bytes([t[i], t[i + 1], t[i + 2], t[i + 3]]);
                [0, 1, 2].map(|c| [0, 1, 2].map(|a| f(12 + 12 * c + 4 * a)))
            })
            .collect();
    }
    let text = String::from_utf8_lossy(bytes);
    let corners: Vec<[f32; 3]> = (text.lines())
        .filter_map(|l| l.trim().strip_prefix("vertex"))
        .map(|rest| {
            let mut n = rest
                .split_whitespace()
                .map(|v| v.parse().unwrap_or(f32::NAN));
            [0; 3].map(|_| n.next().unwrap_or(f32::NAN))
        })
        .collect();
    corners.as_chunks::<3>().0.to_vec()
}

/// How many edges only one triangle has: each edge named by a hash of its two corners
/// (whichever way round), the names sorted, and those that come once counted.
fn open_edges(triangles: &[[[f32; 3]; 3]]) -> u64 {
    let point = |p: [f32; 3]| p.map(f32::to_bits);
    let mut edges: Vec<u64> = Vec::with_capacity(triangles.len() * 3);
    for t in triangles {
        for (a, b) in [(0, 1), (1, 2), (2, 0)] {
            let (a, b) = (point(t[a]), point(t[b]));
            let (a, b) = if a <= b { (a, b) } else { (b, a) };
            edges.push(hash(&[a, b]));
        }
    }
    edges.sort_unstable();
    let mut open = 0;
    let mut i = 0;
    while i < edges.len() {
        let mut j = i + 1;
        while j < edges.len() && edges[j] == edges[i] {
            j += 1;
        }
        if j - i == 1 {
            open += 1;
        }
        i = j;
    }
    open
}

/// FNV-1a over two points' bits.
fn hash(points: &[[u32; 3]; 2]) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for word in points.iter().flatten() {
        for byte in word.to_le_bytes() {
            h ^= u64::from(byte);
            h = h.wrapping_mul(0x0100_0000_01b3);
        }
    }
    h
}

#[cfg(test)]
mod tests {
    use super::*;

    fn folder() -> std::path::PathBuf {
        let dir = std::env::temp_dir().join(format!("pw-health-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    /// A binary STL of `triangles`, each as nine numbers.
    fn binary(triangles: &[[f32; 9]]) -> Vec<u8> {
        let mut bytes = vec![0u8; 80];
        bytes.extend(u32::try_from(triangles.len()).unwrap().to_le_bytes());
        for t in triangles {
            bytes.extend([0u8; 12]);
            for v in t {
                bytes.extend(v.to_le_bytes());
            }
            bytes.extend([0u8; 2]);
        }
        bytes
    }

    const ONE: [f32; 9] = [0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0, 0.0];

    /// The quick check finds the damage the sample library had: empty files, STLs cut
    /// short, no triangles, text STLs that stop early, pictures that won't read.
    #[test]
    fn quick_check() {
        let dir = folder();
        let cases: Vec<(&str, Vec<u8>, Option<Damage>)> = vec![
            ("good.stl", binary(&[ONE]), None),
            ("empty.stl", vec![], Some(Damage::Empty)),
            ("short.stl", binary(&[ONE, ONE])[..120].to_vec(), Some(Damage::CutShort)),
            ("none.stl", binary(&[]), Some(Damage::NoTriangles)),
            // a binary STL may start "solid" too
            ("solid header.stl", {
                let mut b = binary(&[ONE]);
                b[..5].copy_from_slice(b"solid");
                b
            }, None),
            (
                "text.stl",
                b"solid a\nfacet normal 0 0 1\nouter loop\nvertex 0 0 0\nvertex 1 0 0\nvertex 0 1 0\nendloop\nendfacet\nendsolid a\n".to_vec(),
                None,
            ),
            ("stops.stl", b"solid a\nfacet normal 0 0 1\nouter loop\nvertex 0 0 0\n".to_vec(), Some(Damage::NoEnd)),
            ("bare.stl", b"solid a\nendsolid a\n".to_vec(), Some(Damage::NoTriangles)),
            ("photo.png", b"not a picture at all".to_vec(), Some(Damage::BadPicture)),
            ("drawing.svg", b"<svg/>".to_vec(), None),
        ];
        for (name, bytes, _) in &cases {
            std::fs::write(dir.join(name), bytes).unwrap();
        }
        for (name, _, damage) in &cases {
            assert_eq!(quick(&dir.join(name)), *damage, "{name}");
        }
        assert_eq!(quick(&dir.join("gone.stl")), Some(Damage::Unreadable));
        std::fs::remove_dir_all(dir).unwrap();
    }

    /// The thorough check reads every point and edge: a closed model has no open edges, one
    /// triangle has three, and a point that isn't a number is damage.
    #[test]
    fn thorough_check() {
        let dir = folder();
        let (a, b, c, d) = (
            [0.0, 0.0, 0.0],
            [1.0, 0.0, 0.0],
            [0.0, 1.0, 0.0],
            [0.0, 0.0, 1.0],
        );
        let tri = |p: [f32; 3], q: [f32; 3], r: [f32; 3]| {
            [p[0], p[1], p[2], q[0], q[1], q[2], r[0], r[1], r[2]]
        };
        let closed = [tri(a, c, b), tri(a, b, d), tri(b, c, d), tri(c, a, d)];
        std::fs::write(dir.join("closed.stl"), binary(&closed)).unwrap();
        std::fs::write(dir.join("one.stl"), binary(&[ONE])).unwrap();
        let mut nan = ONE;
        nan[4] = f32::NAN;
        std::fs::write(dir.join("nan.stl"), binary(&[nan])).unwrap();
        assert_eq!(
            thorough(&dir.join("closed.stl")),
            Checked {
                damage: None,
                triangles: 4,
                open_edges: 0
            }
        );
        assert_eq!(thorough(&dir.join("one.stl")).open_edges, 3);
        assert_eq!(
            thorough(&dir.join("nan.stl")).damage,
            Some(Damage::BadNumbers)
        );
        std::fs::remove_dir_all(dir).unwrap();
    }
}
