//! Set archives in the Library as a whole: read with the folders, shown as a category,
//! tagged, searched, missing and checked like any file.

use super::super::archive::tests::{manifest_of, stl, zip_of};
use super::super::tests::{folder, importable};
use super::super::*;
use super::*;

/// A library folder with a loose model and a set archive (with a manifest) beside it.
fn library(name: &str) -> (PathBuf, PathBuf) {
    let dir = folder(name);
    std::fs::write(dir.join("loose.stl"), stl(5.0)).unwrap();
    let zip = dir.join("biblica.zip");
    let manifest = manifest_of(
        "Biblica",
        &[("Zed", &["Z.stl", "Z.3mf"]), ("Ay", &["A.stl", "A.3mf"])],
    );
    zip_of(
        &zip,
        &[
            ("manifest.json", &manifest),
            ("A.stl", &stl(10.0)),
            ("A.3mf", b"3mf"),
            ("Z.stl", &stl(20.0)),
            ("Z.3mf", b"3mf"),
            ("A-heightmap.png", b"png"),
            ("Z-heightmap.png", b"png"),
        ],
    );
    (dir, zip)
}

fn read(dir: &Path) -> Clipart {
    let mut clipart = Clipart {
        folders: vec![dir.to_path_buf()],
        ..Clipart::default()
    };
    clipart.read_now(&importable(&["stl", "png"]));
    clipart
}

/// The tiles shown, by label, as the tab would show them with `search` typed.
fn shown(clipart: &mut Clipart, search: &str) -> Vec<String> {
    let ctx = egui::Context::default();
    clipart.search = search.into();
    let (_, _, listing) = clipart.listing.take().unwrap();
    let under = |e: &&Entry| clipart.open.as_ref().is_none_or(|o| e.file.starts_with(o));
    let here: Vec<&Entry> = listing.entries.iter().filter(under).collect();
    let (shown, _, _) = clipart.shown(&ctx, &here);
    let labels = shown.iter().map(|e| label(e)).collect();
    clipart.listing = Some((vec![], Instant::now(), listing));
    labels
}

/// A set archive is a category of the folder tree, named by its manifest and counted with
/// the folder it is in; its tiles follow the manifest, one for each model (not its
/// heightmaps), labelled as it says and tagged with its tags; looking in it shows only them.
#[test]
fn a_set_archive_is_a_category_of_its_own() {
    let (dir, zip) = library("set-category");
    let mut clipart = read(&dir);
    let listing = &clipart.listing.as_ref().unwrap().2;
    assert_eq!(listing.sets[&zip].name, "Biblica");
    assert_eq!(listing.counts[&zip], 2);
    assert_eq!(listing.counts[&dir], 3);
    assert_eq!(folder_name(listing, &zip).0, "Biblica");
    let a = archive::path_of(&zip, "A.stl");
    assert_eq!(
        clipart.index.tags_of(&a).collect::<Vec<_>>(),
        ["letters", "biblica"]
    );
    assert!(clipart.index.fingerprint_of(&a).is_some());
    assert_eq!(clipart.index.damage(&a), None);
    assert_eq!(shown(&mut clipart, ""), ["Zed", "Ay", "loose.stl"]);
    clipart.choose(Some(zip.clone()));
    assert_eq!(shown(&mut clipart, ""), ["Zed", "Ay"]);
    // found by its label, and by its set's tags and name
    clipart.choose(None);
    assert_eq!(shown(&mut clipart, "ay"), ["Ay"]);
    assert_eq!(shown(&mut clipart, "letters"), ["Zed", "Ay"]);
    assert_eq!(shown(&mut clipart, "biblica zed"), ["Zed"]);
    // it is shown in its folder, picked, as a file is; so are its models
    assert!(matches!(show(listing_of(&clipart), zip.clone()), Picked::Locate(z) if z == zip));
    assert!(matches!(
        show(listing_of(&clipart), dir.clone()),
        Picked::ShowFolder(_)
    ));
    assert_eq!(on_shelf(&a), zip);
    std::fs::remove_dir_all(dir).unwrap();
}

fn listing_of(clipart: &Clipart) -> &Listing {
    &clipart.listing.as_ref().unwrap().2
}

/// Tags and favourites given to a set archive's model by hand are kept by the archive's
/// contents and the model's place in it, so they stay when the archive is renamed or moved;
/// the set's own tags can't be taken off.
#[test]
fn tags_and_favourites_follow_a_moved_archive() {
    let (dir, zip) = library("set-tags");
    let mut clipart = read(&dir);
    let a = archive::path_of(&zip, "A.stl");
    clipart
        .index
        .add_tag(std::slice::from_ref(&a), "gold")
        .unwrap();
    clipart
        .index
        .set_favourite(std::slice::from_ref(&a), true)
        .unwrap();
    assert_eq!(
        clipart.index.tags_of_all(std::slice::from_ref(&a)),
        ["gold".to_owned()].into()
    );
    std::fs::create_dir_all(dir.join("sets")).unwrap();
    let moved = dir.join("sets").join("Renamed.zip");
    std::fs::rename(&zip, &moved).unwrap();
    clipart.read_now(&importable(&["stl", "png"]));
    let a = archive::path_of(&moved, "A.stl");
    assert_eq!(
        clipart.index.tags_of(&a).collect::<Vec<_>>(),
        ["gold", "letters", "biblica"]
    );
    assert!(clipart.index.is_favourite(&a));
    assert_eq!(clipart.index.missing(), [] as [PathBuf; 0]);
    std::fs::remove_dir_all(dir).unwrap();
}

/// A set archive gone is one missing tile, not one for each model, and Forget lets all of
/// them go; one that can't be read is still a category, saying so, with nothing in it.
#[test]
fn a_missing_or_broken_archive_is_one_file() {
    let (dir, zip) = library("set-missing");
    let mut clipart = read(&dir);
    std::fs::remove_file(&zip).unwrap();
    clipart.read_now(&importable(&["stl", "png"]));
    let missing: Vec<&Path> = (listing_of(&clipart).entries.iter())
        .filter(|e| e.missing)
        .map(|e| e.file.as_path())
        .collect();
    assert_eq!(missing, [zip.as_path()]);
    clipart.index.forget_missing(&zip).unwrap();
    assert_eq!(clipart.index.missing(), [] as [PathBuf; 0]);
    std::fs::write(&zip, b"not a zip at all").unwrap();
    clipart.read_now(&importable(&["stl", "png"]));
    let listing = listing_of(&clipart);
    assert!(listing.sets[&zip].trouble.is_some());
    assert!(folder_name(listing, &zip).0.contains("biblica"));
    assert_eq!(listing.counts.get(&zip), Some(&0), "in the tree");
    std::fs::remove_dir_all(dir).unwrap();
}

/// Check This File on a set archive's model reads the whole archive: whole, it is fine;
/// cut short, the model is unreadable.
#[test]
fn a_check_reads_the_whole_archive() {
    let (dir, zip) = library("set-check");
    let a = archive::path_of(&zip, "A.stl");
    assert_eq!(index::health::thorough(&a).damage, None);
    let bytes = std::fs::read(&zip).unwrap();
    // the start kept, the directory at the end lost
    std::fs::write(&zip, &bytes[..bytes.len() - 40]).unwrap();
    assert_eq!(
        index::health::thorough(&a).damage,
        Some(index::Damage::Unreadable)
    );
    std::fs::remove_dir_all(dir).unwrap();
}

/// Delete from Disk is greyed out for a set archive's model, and for a mixed pick with one.
#[test]
fn files_in_an_archive_are_not_deleted() {
    let zip = PathBuf::from("lib").join("set.zip");
    let loose = PathBuf::from("lib").join("loose.stl");
    let a = archive::path_of(&zip, "A.stl");
    assert_eq!(archive_of(std::slice::from_ref(&loose)), None);
    assert_eq!(archive_of(&[loose.clone(), a]), Some(zip));
    let ctx = egui::Context::default();
    let mut clicked = (true, true);
    let mut out = ctx.run_ui(egui::RawInput::default(), |ui| {
        clicked.0 = delete_button(ui, std::slice::from_ref(&loose), "Delete".into());
        clicked.1 = delete_button(
            ui,
            &[archive::path_of(Path::new("set.zip"), "A.stl")],
            "Delete".into(),
        );
    });
    out.textures_delta.clear();
    assert_eq!(clicked, (false, false), "nothing pressed");
}

/// A set archive's model is previewed straight from the archive, which is never written.
#[test]
fn previews_come_from_the_archive() {
    let (dir, zip) = library("set-preview");
    let before = std::fs::read(&zip).unwrap();
    let a = archive::path_of(&zip, "A.stl");
    let image = preview::preview(&a, None, None).unwrap();
    assert!(image.width() > 0);
    assert!(matches!(
        properties::measure(&a),
        Ok(properties::Measured::Model { .. })
    ));
    assert_eq!(std::fs::read(&zip).unwrap(), before);
    std::fs::remove_dir_all(dir).unwrap();
}

/// A zip with no manifest is named after itself, its models by their names in name order;
/// models in folders inside it count in it, with no folders of their own in the tree.
#[test]
fn a_zip_without_a_manifest_is_its_models_by_name() {
    let dir = folder("set-plain");
    let zip = dir.join("Western Motif.zip");
    zip_of(
        &zip,
        &[
            ("corner.stl", &stl(10.0)),
            ("animals/horse.stl", &stl(10.0)),
            ("notes.txt", b"hello"),
        ],
    );
    let mut clipart = read(&dir);
    let listing = listing_of(&clipart);
    assert_eq!(folder_name(listing, &zip).0, "Western Motif");
    assert_eq!(listing.counts[&zip], 2);
    assert!(!listing.counts.contains_key(&zip.join("animals")));
    assert_eq!(clipart.index.tags_of(&zip.join("corner.stl")).count(), 0);
    clipart.choose(Some(zip.clone()));
    assert_eq!(shown(&mut clipart, ""), ["horse", "corner"]);
    std::fs::remove_dir_all(dir).unwrap();
}
