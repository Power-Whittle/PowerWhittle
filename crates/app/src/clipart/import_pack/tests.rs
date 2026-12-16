use super::*;
use crate::clipart::archive::tests::{folder, manifest_of, stl, zip_of};

fn importable(extensions: &[&str]) -> Importable {
    extensions.iter().map(|e| (*e).to_owned()).collect()
}

/// A pack with a manifest is checked by it: its name and how many models; one without is
/// named after its zip and its models counted. A zip with no models, or that isn't a zip,
/// is refused, saying why.
#[test]
fn a_pack_is_checked_before_it_is_copied() {
    let dir = folder("pack-check");
    let with = dir.join("biblica.zip");
    let manifest = manifest_of("Biblica", &[("A", &["A.stl"]), ("B", &["B.stl"])]);
    zip_of(
        &with,
        &[
            ("manifest.json", &manifest),
            ("A.stl", &stl(1.0)),
            ("B.stl", &stl(1.0)),
        ],
    );
    let stl_only = importable(&["stl"]);
    let checked = check(&with, &stl_only, &[]).unwrap();
    assert_eq!(
        (checked.name.as_str(), checked.models, checked.manifest),
        ("Biblica", 2, true)
    );
    assert_eq!(checked.bytes, std::fs::metadata(&with).unwrap().len());
    assert_eq!(checked.already, None);
    let plain = dir.join("Western.zip");
    zip_of(&plain, &[("horse.stl", &stl(1.0)), ("readme.txt", b"hi")]);
    let checked = check(&plain, &stl_only, &[]).unwrap();
    assert_eq!((checked.name.as_str(), checked.models), ("Western", 1));
    assert!(!checked.manifest);
    let empty = dir.join("pictures.zip");
    zip_of(&empty, &[("a.png", b"png"), ("../evil.stl", &stl(1.0))]);
    assert!(
        check(&empty, &stl_only, &[])
            .unwrap_err()
            .contains("pictures.zip")
    );
    let junk = dir.join("junk.zip");
    std::fs::write(&junk, b"not a zip").unwrap();
    assert!(check(&junk, &stl_only, &[]).is_err());
    assert!(check(&dir.join("gone.zip"), &stl_only, &[]).is_err());
    std::fs::remove_dir_all(dir).unwrap();
}

/// The same pack already in the library is found by its contents, whatever it is called.
#[test]
fn the_same_pack_already_in_the_library_is_found() {
    let dir = folder("pack-same");
    let download = dir.join("download.zip");
    zip_of(&download, &[("A.stl", &stl(1.0))]);
    let kept = dir.join("Letters.zip");
    std::fs::copy(&download, &kept).unwrap();
    let other = dir.join("Other.zip");
    zip_of(&other, &[("B.stl", &stl(2.0))]);
    let known = [other.clone(), kept.clone()];
    let checked = check(&download, &importable(&["stl"]), &known).unwrap();
    assert_eq!(checked.already, Some(kept));
    let checked = check(&download, &importable(&["stl"]), &[other]).unwrap();
    assert_eq!(checked.already, None);
    std::fs::remove_dir_all(dir).unwrap();
}

/// A name taken gets " (2)", then " (3)".
#[test]
fn a_name_taken_gets_a_number() {
    let dir = folder("pack-name");
    assert_eq!(free_name(&dir, "Set.zip"), dir.join("Set.zip"));
    std::fs::write(dir.join("Set.zip"), b"1").unwrap();
    assert_eq!(free_name(&dir, "Set.zip"), dir.join("Set (2).zip"));
    std::fs::write(dir.join("Set (2).zip"), b"2").unwrap();
    assert_eq!(free_name(&dir, "Set.zip"), dir.join("Set (3).zip"));
    std::fs::remove_dir_all(dir).unwrap();
}

/// A copy counts its bytes, leaves the original where it was, and a copy stopped leaves
/// nothing behind.
#[test]
fn copied_not_moved_and_a_stopped_copy_leaves_nothing() {
    let dir = folder("pack-copy");
    let from = dir.join("pack.zip");
    let bytes: Vec<u8> = (0..3_000_000u32).map(|i| (i % 251) as u8).collect();
    std::fs::write(&from, &bytes).unwrap();
    let to = dir.join("library").join("pack.zip");
    std::fs::create_dir_all(to.parent().unwrap()).unwrap();
    let (done, cancel) = (AtomicU64::new(0), AtomicBool::new(false));
    copy(&from, &to, &done, &cancel).unwrap();
    assert_eq!(std::fs::read(&to).unwrap(), bytes);
    assert_eq!(std::fs::read(&from).unwrap(), bytes, "the original stays");
    assert_eq!(done.load(Ordering::Relaxed), bytes.len() as u64);
    let stopped = dir.join("library").join("stopped.zip");
    cancel.store(true, Ordering::Relaxed);
    assert!(copy(&from, &stopped, &done, &cancel).is_err());
    assert!(!stopped.exists());
    assert!(!stopped.with_extension("zip.part").exists());
    std::fs::remove_dir_all(dir).unwrap();
}

/// The folder offered is the one used last while it is in the library, else the first.
#[test]
fn the_folder_offered_is_the_one_used_last() {
    let dir = folder("pack-target");
    let (a, b) = (dir.join("a"), dir.join("b"));
    let inside = b.join("packs");
    std::fs::create_dir_all(&inside).unwrap();
    std::fs::create_dir_all(&a).unwrap();
    let folders = [a.clone(), b];
    assert_eq!(default_target(&folders, None), Some(a.clone()));
    assert_eq!(default_target(&folders, Some(&inside)), Some(inside));
    assert_eq!(
        default_target(&folders, Some(&dir.join("elsewhere"))),
        Some(a)
    );
    assert_eq!(default_target(&[], None), None);
    std::fs::remove_dir_all(dir).unwrap();
}

/// The whole import: checked, copied into the folder picked, and its category opened.
#[test]
fn an_imported_pack_opens_as_its_category() {
    let dir = folder("pack-import");
    let library = dir.join("library");
    std::fs::create_dir_all(&library).unwrap();
    let download = dir.join("Downloads").join("Biblica.zip");
    std::fs::create_dir_all(download.parent().unwrap()).unwrap();
    let manifest = manifest_of("Biblica", &[("A", &["A.stl"])]);
    zip_of(
        &download,
        &[("manifest.json", &manifest), ("A.stl", &stl(1.0))],
    );
    std::fs::write(library.join("Biblica.zip"), b"someone else's").unwrap();
    let mut clipart = Clipart {
        folders: vec![library.clone()],
        kinds: importable(&["stl"]),
        ..Clipart::default()
    };
    clipart.import_pack(download.clone(), None, None);
    clipart.wait_import();
    let checked = clipart.import_checked().unwrap().unwrap().clone();
    assert_eq!((checked.name.as_str(), checked.models), ("Biblica", 1));
    clipart.confirm_import();
    clipart.wait_import();
    let copied = library.join("Biblica (2).zip");
    assert!(clipart.importing.is_none(), "done");
    assert_eq!(clipart.open.as_deref(), Some(copied.as_path()));
    assert!(download.exists(), "copied, not moved");
    clipart.read_now(&importable(&["stl"]));
    let listing = &clipart.listing.as_ref().unwrap().2;
    assert_eq!(listing.sets[&copied].name, "Biblica");
    // the same pack again: found, and offered instead of a third copy
    clipart.import_pack(download, None, None);
    clipart.wait_import();
    let checked = clipart.import_checked().unwrap().unwrap();
    assert_eq!(checked.already.as_deref(), Some(copied.as_path()));
    std::fs::remove_dir_all(dir).unwrap();
}
