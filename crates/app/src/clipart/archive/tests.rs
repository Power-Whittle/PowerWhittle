use super::*;
use std::io::Write as _;

/// A folder of its own for one test.
pub(in crate::clipart) fn folder(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("pw-archive-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

/// A small text STL: one triangle, `size` mm across.
pub(in crate::clipart) fn stl(size: f64) -> Vec<u8> {
    format!(
        "solid t\nfacet normal 0 0 1\nouter loop\nvertex 0 0 0\nvertex {size} 0 0\nvertex 0 {size} 1\nendloop\nendfacet\nendsolid t\n"
    )
    .into_bytes()
}

/// Writes a zip at `at` holding `files` (name, bytes), in that order.
pub(in crate::clipart) fn zip_of(at: &Path, files: &[(&str, &[u8])]) {
    let mut zip = zip::ZipWriter::new(std::fs::File::create(at).unwrap());
    let options = zip::write::SimpleFileOptions::default()
        .compression_method(zip::CompressionMethod::Deflated);
    for (name, bytes) in files {
        zip.start_file(*name, options).unwrap();
        zip.write_all(bytes).unwrap();
    }
    zip.finish().unwrap();
}

/// A manifest for a set named `name`, with `items` (label, files).
pub(in crate::clipart) fn manifest_of(name: &str, items: &[(&str, &[&str])]) -> Vec<u8> {
    let items: Vec<serde_json::Value> = (items.iter())
        .map(|(label, files)| {
            serde_json::json!({
                "label": label,
                "files": files,
                "heightmap": format!("{label}-heightmap.png"),
            })
        })
        .collect();
    serde_json::to_vec(&serde_json::json!({
        "format": "powerwhittle-set",
        "version": 1,
        "name": name,
        "kind": "Alphabet",
        "tags": ["letters", "biblica"],
        "units": "mm",
        "items": items,
    }))
    .unwrap()
}

fn importable(extensions: &[&str]) -> Importable {
    extensions.iter().map(|e| (*e).to_owned()).collect()
}

fn labels(set: &Set) -> Vec<(&str, &str)> {
    (set.tiles.iter())
        .map(|t| (t.label.as_str(), t.member.as_str()))
        .collect()
}

/// With a manifest, the set is named by it, tagged by it, and its tiles follow its items in
/// order with their labels; an item in both STL and 3MF is one tile, opened as the 3MF when
/// 3MF can be imported (else the STL). Items whose files aren't in the archive are passed
/// over.
#[test]
fn a_manifest_names_orders_and_labels_the_tiles() {
    let dir = folder("manifest");
    let at = dir.join("biblica.zip");
    let manifest = manifest_of(
        "Biblica Letters",
        &[
            ("Zed", &["Z.stl", "Z.3mf"]),
            ("Ay", &["A.stl", "A.3mf"]),
            ("Gone", &["nowhere.stl"]),
        ],
    );
    zip_of(
        &at,
        &[
            ("manifest.json", &manifest),
            ("A.stl", &stl(10.0)),
            ("A.3mf", b"3mf"),
            ("Z.stl", &stl(20.0)),
            ("Z.3mf", b"3mf"),
            ("A-heightmap.png", b"png"),
        ],
    );
    let set = read(&at, &importable(&["stl"])).unwrap();
    assert_eq!(set.name, "Biblica Letters");
    assert_eq!(set.kind.as_deref(), Some("Alphabet"));
    assert_eq!(set.tags, ["letters", "biblica"]);
    assert!(set.manifest);
    assert_eq!(labels(&set), [("Zed", "Z.stl"), ("Ay", "A.stl")]);
    let set = read(&at, &importable(&["stl", "3mf"])).unwrap();
    assert_eq!(labels(&set), [("Zed", "Z.3mf"), ("Ay", "A.3mf")]);
    std::fs::remove_dir_all(dir).unwrap();
}

/// Without a manifest, the set is named after the archive and its tiles are its models by
/// name, each labelled by its file's name; pictures and other files aren't tiles.
#[test]
fn without_a_manifest_the_models_are_listed_by_name() {
    let dir = folder("no-manifest");
    let at = dir.join("Western Motif.zip");
    zip_of(
        &at,
        &[
            ("corner.stl", &stl(10.0)),
            ("animals/horse.stl", &stl(10.0)),
            ("animals/horse.3mf", b"3mf"),
            ("boot.obj", b"o boot"),
            ("readme.txt", b"hello"),
            ("corner-heightmap.png", b"png"),
        ],
    );
    let set = read(&at, &importable(&["stl", "obj"])).unwrap();
    assert_eq!(set.name, "Western Motif");
    assert!(!set.manifest && set.tags.is_empty());
    assert_eq!(
        labels(&set),
        [
            ("horse", "animals/horse.stl"),
            ("boot", "boot.obj"),
            ("corner", "corner.stl")
        ]
    );
    std::fs::remove_dir_all(dir).unwrap();
}

/// A manifest of another format or version, or one that won't read, is passed over: the
/// models are listed by name, and nothing fails.
#[test]
fn an_unknown_manifest_falls_back_to_the_names() {
    let dir = folder("unknown");
    for (i, manifest) in [
        br#"{"format":"powerwhittle-set","version":2,"name":"Future","items":[]}"#.to_vec(),
        br#"{"format":"someone-else","version":1,"name":"Other","items":[]}"#.to_vec(),
        b"{ not json".to_vec(),
    ]
    .iter()
    .enumerate()
    {
        let at = dir.join(format!("set{i}.zip"));
        zip_of(&at, &[("manifest.json", manifest), ("B.stl", &stl(5.0))]);
        let set = read(&at, &importable(&["stl"])).unwrap();
        assert_eq!(set.name, format!("set{i}"));
        assert!(!set.manifest);
        assert_eq!(labels(&set), [("B", "B.stl")]);
    }
    let broken = dir.join("broken.zip");
    std::fs::write(&broken, b"not a zip").unwrap();
    assert!(read(&broken, &importable(&["stl"])).is_err());
    std::fs::remove_dir_all(dir).unwrap();
}

/// Paths that would lead out of the folder a model is taken out into are refused: listed as
/// no tile, and never read.
#[test]
fn paths_out_of_the_archive_are_refused() {
    for bad in [
        "../evil.stl",
        "a/../../evil.stl",
        "/etc/evil.stl",
        "\\evil.stl",
        "C:/evil.stl",
        "c:evil.stl",
        "",
    ] {
        assert!(!safe(bad), "{bad}");
    }
    for good in ["A.stl", "letters/A.stl", "a b/c.d.stl"] {
        assert!(safe(good), "{good}");
    }
    let dir = folder("slip");
    let at = dir.join("slip.zip");
    zip_of(&at, &[("../evil.stl", &stl(1.0)), ("fine.stl", &stl(1.0))]);
    let set = read(&at, &importable(&["stl"])).unwrap();
    assert_eq!(labels(&set), [("fine", "fine.stl")]);
    assert!(read_member(&at, "../evil.stl").is_err());
    let evil = path_of(&at, "../evil.stl");
    let cache = dir.join("cache");
    assert!(on_disk_in(&evil, &cache).is_err() || !dir.join("evil.stl").exists());
    assert!(!dir.join("evil.stl").exists());
    std::fs::remove_dir_all(dir).unwrap();
}

/// A model's path in an archive goes there and back, on any computer's separators; a loose
/// file isn't in one.
#[test]
fn members_are_known_by_a_path_inside_the_archive() {
    let zip = PathBuf::from("lib").join("sets").join("Biblica.zip");
    let a = path_of(&zip, "letters/A.stl");
    assert_eq!(a, zip.join("letters").join("A.stl"));
    assert_eq!(split(&a), Some((zip.clone(), "letters/A.stl".to_owned())));
    assert!(is_member(&a));
    assert_eq!(split(&zip), None);
    assert!(!is_member(&PathBuf::from("lib").join("A.stl")));
    // the archive is the folder named as a zip, not a file in it
    assert_eq!(split(&zip.join("inner.zip")).map(|(z, _)| z), Some(zip));
}

/// A model is read from its archive, and taken out into the cache only to be opened: once,
/// kept while the archive is unchanged, the archive itself never written to.
#[test]
fn a_model_is_taken_out_once_and_the_archive_left_alone() {
    let dir = folder("take-out");
    let at = dir.join("set.zip");
    zip_of(&at, &[("letters/A.stl", &stl(10.0))]);
    let before = std::fs::read(&at).unwrap();
    let a = path_of(&at, "letters/A.stl");
    assert_eq!(bytes(&a).unwrap(), stl(10.0));
    let cache = dir.join("cache");
    let out = on_disk_in(&a, &cache).unwrap();
    assert!(out.starts_with(&cache));
    assert_eq!(std::fs::read(&out).unwrap(), stl(10.0));
    assert_eq!(out.file_name().unwrap(), "A.stl");
    std::fs::write(&out, stl(10.0)).unwrap();
    assert_eq!(on_disk_in(&a, &cache).unwrap(), out, "kept");
    // a loose file is opened where it is
    let loose = dir.join("loose.stl");
    assert_eq!(on_disk_in(&loose, &cache).unwrap(), loose);
    assert_eq!(
        std::fs::read(&at).unwrap(),
        before,
        "the archive is never written"
    );
    // a changed archive's models are taken out again, from it
    zip_of(&at, &[("letters/A.stl", &stl(30.0))]);
    let again = on_disk_in(&a, &cache).unwrap();
    assert_ne!(again, out);
    assert_eq!(std::fs::read(&again).unwrap(), stl(30.0));
    // gone from the archive: says so
    assert!(on_disk_in(&path_of(&at, "letters/B.stl"), &cache).is_err());
    std::fs::remove_dir_all(dir).unwrap();
}

/// A whole archive checks as whole; one cut short doesn't.
#[test]
fn an_archive_is_checked_as_one_file() {
    let dir = folder("whole");
    let at = dir.join("set.zip");
    let big: Vec<u8> = (0..200_000u32).flat_map(u32::to_le_bytes).collect();
    zip_of(&at, &[("A.stl", &big), ("B.stl", &stl(1.0))]);
    assert!(whole(&at));
    let bytes = std::fs::read(&at).unwrap();
    std::fs::write(&at, &bytes[..bytes.len() / 2]).unwrap();
    assert!(!whole(&at));
    assert!(!whole(&dir.join("gone.zip")));
    std::fs::remove_dir_all(dir).unwrap();
}

/// An archive is read again only once it has changed.
#[test]
fn an_archive_is_read_once_while_unchanged() {
    let dir = folder("kept");
    let at = dir.join("set.zip");
    zip_of(&at, &[("A.stl", &stl(1.0))]);
    let kinds = importable(&["stl"]);
    let first = read_kept(&at, &kinds);
    let again = read_kept(&at, &kinds);
    assert!(Arc::ptr_eq(&first, &again));
    std::thread::sleep(std::time::Duration::from_millis(20));
    zip_of(&at, &[("A.stl", &stl(1.0)), ("B.stl", &stl(1.0))]);
    let changed = read_kept(&at, &kinds);
    assert_eq!(changed.as_ref().as_ref().unwrap().tiles.len(), 2);
    std::fs::remove_dir_all(dir).unwrap();
}
