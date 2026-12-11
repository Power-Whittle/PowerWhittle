use super::*;
use crate::{Choice, Part, Reason, write};
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

/// A settings folder of its own for one test, emptied first.
fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "powerwhittle-restore-{name}-{}",
        std::process::id()
    ));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir
}

fn put(dir: &Path, path: &str, text: &str) {
    let path = dir.join(path);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, text).unwrap();
}

fn read(dir: &Path, path: &str) -> String {
    fs::read_to_string(dir.join(path)).unwrap()
}

fn json(dir: &Path, path: &str) -> serde_json::Value {
    serde_json::from_str(&read(dir, path)).unwrap()
}

/// The names of the things listed under `key` in the JSON file at `path`.
fn names(dir: &Path, path: &str, key: &str) -> Vec<String> {
    json(dir, path)[key]
        .as_array()
        .unwrap()
        .iter()
        .map(|t| t["name"].as_str().unwrap().to_owned())
        .collect()
}

const OPTIONS: &str = r#"{"general":{"layout":"canvas"},"web_api":{"enabled":true,"token":"secret"},
    "modules":{"values":{},"secrets":{"ornament":{"key":"key-xyz"}}}}"#;

/// A settings folder with something in every part that restores.
fn settings_folder(name: &str) -> PathBuf {
    let dir = scratch(name);
    put(&dir, "options.json", OPTIONS);
    put(&dir, "job-times.json", r#"{"seconds":{"apply:x":1.0}}"#);
    put(
        &dir,
        "machines.json",
        r#"{"machines":[{"name":"Router","width":800.0}],"active":0}"#,
    );
    put(&dir, "posts/my router.pp", "post");
    put(
        &dir,
        "tools.json",
        r#"{"tools":[{"name":"3 mm End Mill","feed_rate":800.0},{"name":"V-Bit","feed_rate":500.0}],
            "materials":["Oak"]}"#,
    );
    put(
        &dir,
        "materials.json",
        r#"{"materials":[{"name":"Oak","class":"hardwoods"}]}"#,
    );
    put(&dir, "templates/signs/oval.ccjobt", "oval");
    put(&dir, "gadgets/hello.lua", "print('hello')");
    put(&dir, "clipart.json", r#"["/home/me/clipart"]"#);
    put(&dir, "words.txt", "Whittle\nFluidNC");
    put(
        &dir,
        "addons/depth/installed.json",
        r#"{"version":"0.2.0"}"#,
    );
    put(&dir, "unsigned-code-allowed.json", r#"{"hello":"abc"}"#);
    dir
}

/// A backup of every part of `dir`, secrets as `secrets` says, at `name` beside it.
fn back_up(dir: &Path, secrets: bool) -> PathBuf {
    let to = dir.with_extension("ccbackup");
    let choice = Choice {
        secrets,
        ..Choice::default()
    };
    write(dir, &choice, Reason::ByHand, "0.9.0", 100, &to).unwrap();
    to
}

/// Every file under `dir` and what it holds, to see that nothing changed.
fn snapshot(dir: &Path) -> BTreeMap<PathBuf, Vec<u8>> {
    fn walk(dir: &Path, found: &mut BTreeMap<PathBuf, Vec<u8>>) {
        for entry in fs::read_dir(dir).unwrap().flatten() {
            let path = entry.path();
            if path.is_dir() {
                walk(&path, found);
            } else {
                found.insert(path.clone(), fs::read(&path).unwrap());
            }
        }
    }
    let mut found = BTreeMap::new();
    walk(dir, &mut found);
    found
}

/// The same way for every part that offers it, Skip for the rest.
fn every(way: Way) -> Plan {
    Plan {
        ways: Part::ALL
            .into_iter()
            .map(|p| {
                (
                    p,
                    if p.ways().contains(&way) {
                        way
                    } else {
                        Way::Skip
                    },
                )
            })
            .collect(),
        secrets: false,
    }
}

fn only(part: Part, way: Way) -> Plan {
    Plan {
        ways: [(part, way)].into(),
        secrets: false,
    }
}

#[test]
fn replace_gives_back_what_was_backed_up() {
    let dir = settings_folder("round-trip");
    let before = snapshot(&dir);
    let file = back_up(&dir, false);

    put(&dir, "words.txt", "Changed");
    put(&dir, "tools.json", r#"{"tools":[{"name":"Other"}]}"#);
    put(
        &dir,
        "options.json",
        r#"{"general":{"layout":"ribbon"},"web_api":{"token":"secret"},
        "modules":{"values":{},"secrets":{"ornament":{"key":"key-xyz"}}}}"#,
    );
    put(&dir, "templates/signs/new.ccjobt", "added since");
    fs::remove_file(dir.join("posts/my router.pp")).unwrap();
    put(&dir, "materials.json", r#"{"materials":[]}"#);

    let opened = open(&file).unwrap();
    let restored = opened.restore(&dir, &every(Way::Replace)).unwrap();
    assert!(restored.contains(&Part::Settings) && restored.contains(&Part::BitLibrary));

    let after = snapshot(&dir);
    let options = dir.join("options.json");
    for (path, bytes) in &before {
        if *path == options {
            // the backup left the secrets out; the ones here are kept
            let was: serde_json::Value = serde_json::from_slice(bytes).unwrap();
            assert_eq!(json(&dir, "options.json"), was);
        } else {
            assert_eq!(after.get(path), Some(bytes), "{}", path.display());
        }
    }
    assert!(
        !dir.join("templates/signs/new.ccjobt").exists(),
        "Replace takes out what the backup did not have"
    );
}

#[test]
fn merge_adds_what_is_missing_and_keeps_what_is_here() {
    let dir = settings_folder("merge");
    let file = back_up(&dir, false);

    put(
        &dir,
        "tools.json",
        r#"{"tools":[{"name":"V-Bit","feed_rate":999.0},{"name":"Mine","feed_rate":1.0}],
            "materials":["Pine"]}"#,
    );
    put(&dir, "words.txt", "Mine\n");
    put(&dir, "templates/signs/oval.ccjobt", "my oval");
    fs::remove_dir_all(dir.join("gadgets")).unwrap();
    put(
        &dir,
        "machines.json",
        r#"{"machines":[{"name":"Laser"}],"active":0}"#,
    );
    put(&dir, "clipart.json", r#"["/home/me/other"]"#);

    let opened = open(&file).unwrap();
    opened.restore(&dir, &every(Way::Merge)).unwrap();

    // the bit here keeps its own settings; the one missing comes back
    assert_eq!(
        names(&dir, "tools.json", "tools"),
        ["V-Bit", "Mine", "3 mm End Mill"]
    );
    assert_eq!(json(&dir, "tools.json")["tools"][0]["feed_rate"], 999.0);
    assert_eq!(
        json(&dir, "tools.json")["materials"],
        serde_json::json!(["Pine", "Oak"])
    );
    assert_eq!(read(&dir, "words.txt"), "Mine\nWhittle\nFluidNC\n");
    assert_eq!(read(&dir, "templates/signs/oval.ccjobt"), "my oval");
    assert_eq!(read(&dir, "gadgets/hello.lua"), "print('hello')");
    assert_eq!(
        names(&dir, "machines.json", "machines"),
        ["Laser", "Router"]
    );
    assert_eq!(json(&dir, "machines.json")["active"], 0);
    assert_eq!(
        json(&dir, "clipart.json"),
        serde_json::json!(["/home/me/other", "/home/me/clipart"])
    );
}

#[test]
fn skip_leaves_a_part_as_it_is() {
    let dir = settings_folder("skip");
    let file = back_up(&dir, false);
    put(&dir, "words.txt", "Changed");
    put(&dir, "tools.json", r#"{"tools":[{"name":"Other"}]}"#);
    let mut plan = only(Part::Words, Way::Replace);
    plan.ways.insert(Part::BitLibrary, Way::Skip);

    let restored = open(&file).unwrap().restore(&dir, &plan).unwrap();
    assert_eq!(restored, [Part::Words]);
    assert_eq!(read(&dir, "words.txt"), "Whittle\nFluidNC");
    assert_eq!(names(&dir, "tools.json", "tools"), ["Other"]);
}

#[test]
fn replace_leaves_the_other_parts_files_alone() {
    let dir = settings_folder("replace-one");
    let file = back_up(&dir, false);
    put(&dir, "templates/mine.ccjobt", "mine");
    put(&dir, "gadgets/new.lua", "new");
    open(&file)
        .unwrap()
        .restore(&dir, &only(Part::Templates, Way::Replace))
        .unwrap();
    assert!(!dir.join("templates/mine.ccjobt").exists());
    assert_eq!(read(&dir, "gadgets/new.lua"), "new");
}

#[test]
fn the_preview_counts_what_each_part_holds_and_what_is_here() {
    let dir = settings_folder("preview");
    let file = back_up(&dir, false);
    put(&dir, "tools.json", r#"{"tools":[{"name":"V-Bit"}]}"#);
    put(&dir, "words.txt", "Whittle\nMine\nMore");
    fs::remove_dir_all(dir.join("templates")).unwrap();

    let looks = open(&file).unwrap().preview(&dir);
    let look = |part| looks.iter().find(|l| l.part == part).unwrap();
    let counts = |part| {
        let l = look(part);
        (l.in_backup, l.here, l.not_here)
    };
    assert_eq!(counts(Part::BitLibrary), (2, 1, 1));
    assert_eq!(counts(Part::Words), (2, 3, 1));
    assert_eq!(counts(Part::Templates), (1, 0, 1));
    assert_eq!(counts(Part::Machines), (2, 2, 0));
    assert_eq!(look(Part::Settings).ways, [Way::Skip, Way::Replace]);
    assert_eq!(
        look(Part::BitLibrary).ways,
        [Way::Skip, Way::Merge, Way::Replace]
    );
    assert_eq!(look(Part::AddOns).ways, [Way::Skip]);
    assert_eq!(look(Part::UnsignedAllowed).ways, [Way::Skip]);
    assert_eq!(looks.len(), Part::ALL.len());
}

#[test]
fn only_the_parts_backed_up_are_in_the_preview() {
    let dir = settings_folder("preview-parts");
    let to = dir.with_extension("ccbackup");
    let choice = Choice {
        parts: [Part::Words].into(),
        secrets: false,
    };
    write(&dir, &choice, Reason::ByHand, "0.9.0", 1, &to).unwrap();
    let looks = open(&to).unwrap().preview(&dir);
    assert_eq!(
        looks.iter().map(|l| l.part).collect::<Vec<_>>(),
        [Part::Words]
    );
    // a part the backup does not have is never restored, whatever the plan says
    let restored = open(&to)
        .unwrap()
        .restore(&dir, &only(Part::BitLibrary, Way::Replace))
        .unwrap();
    assert_eq!(restored, [] as [Part; 0]);
    assert!(dir.join("tools.json").exists());
}

#[test]
fn the_web_api_token_comes_back_only_when_it_is_in_the_backup_and_ticked() {
    let dir = settings_folder("token");
    let with = back_up(&dir, true);
    let without = dir.with_extension("plain.ccbackup");
    write(
        &dir,
        &Choice::default(),
        Reason::ByHand,
        "0.9.0",
        1,
        &without,
    )
    .unwrap();
    assert!(open(&with).unwrap().has_secrets());
    assert!(!open(&without).unwrap().has_secrets());

    let mine = r#"{"general":{"layout":"ribbon"},"web_api":{"enabled":true,"token":"mine"}}"#;
    let token = |dir: &Path| json(dir, "options.json")["web_api"]["token"].clone();
    let mut plan = only(Part::Settings, Way::Replace);

    put(&dir, "options.json", mine);
    open(&with).unwrap().restore(&dir, &plan).unwrap();
    assert_eq!(token(&dir), "mine", "not ticked: the token here stays");
    assert_eq!(json(&dir, "options.json")["general"]["layout"], "canvas");
    assert!(
        json(&dir, "options.json")["modules"]
            .get("secrets")
            .is_none()
    );

    plan.secrets = true;
    put(&dir, "options.json", mine);
    open(&with).unwrap().restore(&dir, &plan).unwrap();
    assert_eq!(token(&dir), "secret", "ticked: the backup's token");
    assert_eq!(
        json(&dir, "options.json")["modules"]["secrets"]["ornament"]["key"],
        "key-xyz"
    );

    put(&dir, "options.json", mine);
    open(&without).unwrap().restore(&dir, &plan).unwrap();
    assert_eq!(token(&dir), "mine", "ticked, but none in the backup");
}

#[test]
fn a_file_that_is_not_a_backup_is_refused() {
    let dir = settings_folder("not-zip");
    let file = dir.with_extension("ccbackup");
    fs::write(&file, "not a zip at all").unwrap();
    assert!(matches!(open(&file), Err(crate::Error::NotABackup(_))));
}

/// A zip at `to` holding `files` (name and contents) as they are.
fn zip_of(to: &Path, files: &[(&str, &[u8])]) {
    use std::io::Write as _;
    let mut zip = zip::ZipWriter::new(fs::File::create(to).unwrap());
    for (name, bytes) in files {
        zip.start_file(*name, zip::write::SimpleFileOptions::default())
            .unwrap();
        zip.write_all(bytes).unwrap();
    }
    zip.finish().unwrap();
}

/// The manifest and files of the backup at `file`, to make a broken copy of.
fn contents(file: &Path) -> (crate::Manifest, Vec<(String, Vec<u8>)>) {
    use std::io::Read as _;
    let mut zip = zip::ZipArchive::new(fs::File::open(file).unwrap()).unwrap();
    let manifest = crate::read_manifest(file).unwrap();
    let files = manifest
        .files
        .iter()
        .map(|e| {
            let mut bytes = vec![];
            zip.by_name(&format!("settings/{}", e.path))
                .unwrap()
                .read_to_end(&mut bytes)
                .unwrap();
            (e.path.clone(), bytes)
        })
        .collect();
    (manifest, files)
}

/// A backup like the one at `file`, with `change` made to its manifest and files.
fn broken(
    file: &Path,
    change: impl FnOnce(&mut crate::Manifest, &mut Vec<(String, Vec<u8>)>),
) -> PathBuf {
    let (mut manifest, mut files) = contents(file);
    change(&mut manifest, &mut files);
    let to = file.with_extension("broken.ccbackup");
    let json = serde_json::to_vec(&manifest).unwrap();
    let mut all: Vec<(String, Vec<u8>)> = vec![("manifest.json".to_owned(), json)];
    all.extend(files.into_iter().map(|(p, b)| (format!("settings/{p}"), b)));
    let named: Vec<(&str, &[u8])> = all
        .iter()
        .map(|(p, b)| (p.as_str(), b.as_slice()))
        .collect();
    zip_of(&to, &named);
    to
}

#[test]
fn a_damaged_or_foreign_backup_is_refused_and_changes_nothing() {
    let dir = settings_folder("damaged");
    let file = back_up(&dir, false);
    put(&dir, "words.txt", "Changed");
    let before = snapshot(&dir);

    let foreign = dir.with_extension("foreign.ccbackup");
    zip_of(&foreign, &[("readme.txt", b"just a zip")]);
    let altered = broken(&file, |_, files| {
        let words = files.iter_mut().find(|(p, _)| p == "words.txt").unwrap();
        words.1 = b"Tampered".to_vec();
    });
    let missing = broken(&file, |_, files| files.retain(|(p, _)| p != "tools.json"));
    let outside = broken(&file, |manifest, files| {
        let words = manifest
            .files
            .iter_mut()
            .find(|e| e.path == "words.txt")
            .unwrap();
        words.path = "../escaped.txt".to_owned();
        files.iter_mut().find(|(p, _)| p == "words.txt").unwrap().0 = "../escaped.txt".to_owned();
    });
    let other_part = broken(&file, |manifest, files| {
        // a file claimed by Spelling words that would land on the options
        let words = manifest
            .files
            .iter_mut()
            .find(|e| e.path == "words.txt")
            .unwrap();
        words.path = "options.json".to_owned();
        files.retain(|(p, _)| p != "options.json");
        files.iter_mut().find(|(p, _)| p == "words.txt").unwrap().0 = "options.json".to_owned();
        manifest
            .files
            .retain(|e| !(e.path == "options.json" && e.part == Part::Settings));
    });

    for bad in [&foreign, &altered, &missing, &outside, &other_part] {
        let refused = open(bad);
        assert!(refused.is_err(), "{} was opened", bad.display());
        let why = refused.err().unwrap().to_string();
        assert!(
            why.contains("not a PowerWhittle backup") || why.contains("damaged"),
            "{why}"
        );
    }
    assert_eq!(snapshot(&dir), before, "nothing changed");
    assert!(!dir.parent().unwrap().join("escaped.txt").exists());
}

#[test]
fn merging_into_a_file_here_that_will_not_read_is_refused_before_anything_changes() {
    let dir = settings_folder("unreadable-here");
    let file = back_up(&dir, false);
    put(&dir, "tools.json", "{ half written");
    put(&dir, "words.txt", "Changed");
    let before = snapshot(&dir);
    let mut plan = only(Part::BitLibrary, Way::Merge);
    plan.ways.insert(Part::Words, Way::Replace);
    let refused = open(&file).unwrap().restore(&dir, &plan);
    assert!(
        matches!(&refused, Err(crate::Error::CannotMerge(path)) if path.ends_with("tools.json")),
        "{refused:?}"
    );
    assert_eq!(snapshot(&dir), before);
}

#[test]
fn a_way_a_part_does_not_offer_is_refused() {
    let dir = settings_folder("not-offered");
    let file = back_up(&dir, false);
    let before = snapshot(&dir);
    for (part, way) in [
        (Part::Settings, Way::Merge),
        (Part::AddOns, Way::Replace),
        (Part::UnsignedAllowed, Way::Merge),
    ] {
        let refused = open(&file).unwrap().restore(&dir, &only(part, way));
        assert!(
            matches!(refused, Err(crate::Error::NotOffered(p, w)) if p == part && w == way),
            "{part:?} {way:?}"
        );
    }
    assert_eq!(snapshot(&dir), before);
}

#[test]
fn a_restored_file_leaves_no_half_written_copy_beside_it() {
    let dir = settings_folder("no-part-file");
    let file = back_up(&dir, false);
    put(&dir, "words.txt", "Changed");
    open(&file)
        .unwrap()
        .restore(&dir, &every(Way::Replace))
        .unwrap();
    let leftovers: Vec<_> = snapshot(&dir)
        .into_keys()
        .filter(|p| p.to_string_lossy().ends_with(TEMPORARY))
        .collect();
    assert!(leftovers.is_empty(), "{leftovers:?}");
}

#[cfg(unix)]
#[test]
fn a_part_whose_folder_is_a_link_elsewhere_is_never_restored_into() {
    let dir = settings_folder("linked");
    put(&dir, "fonts/mine.vfont", "mine");
    let file = back_up(&dir, false);
    // fonts now a link to another program's folder
    let elsewhere = dir.with_extension("elsewhere");
    let _ = fs::remove_dir_all(&elsewhere);
    put(&elsewhere, "theirs.vfont", "theirs");
    fs::remove_dir_all(dir.join("fonts")).unwrap();
    std::os::unix::fs::symlink(&elsewhere, dir.join("fonts")).unwrap();
    let before = snapshot(&elsewhere);
    for way in [Way::Replace, Way::Merge] {
        let refused = open(&file)
            .unwrap()
            .restore(&dir, &only(Part::Brushes, way));
        assert!(
            matches!(&refused, Err(crate::Error::Linked(path)) if path.ends_with("fonts")),
            "{way:?}: {refused:?}"
        );
    }
    assert_eq!(snapshot(&elsewhere), before, "nothing there changed");
}
