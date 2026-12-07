use super::*;

/// A new, empty folder for a test, and the index file beside it.
fn folder(name: &str) -> (PathBuf, PathBuf) {
    let dir = std::env::temp_dir().join(format!("pw-index-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join("library")).unwrap();
    (dir.join("library"), dir.join("library-index.json"))
}

fn tidy(root: &Path) {
    std::fs::remove_dir_all(root.parent().unwrap()).unwrap();
}

/// The folders read again: every file in `root` listed, and fingerprinted now.
fn read(index: &mut Index, root: &Path) {
    let mut listed = vec![];
    for entry in walk(root) {
        listed.push((entry.clone(), seen(&entry)));
    }
    let roots = [root.to_path_buf()];
    for (file, seen) in index.listed(&listed, &roots, &roots) {
        index.learn(&file, seen, fingerprint::of(&file).ok(), None);
    }
}

/// The files in `root` and the folders in it, but not hidden ones.
fn walk(root: &Path) -> Vec<PathBuf> {
    let mut all = vec![];
    for entry in std::fs::read_dir(root).unwrap().flatten() {
        let path = entry.path();
        if entry.file_name().to_string_lossy().starts_with('.') {
            continue;
        }
        if path.is_dir() {
            all.extend(walk(&path));
        } else {
            all.push(path);
        }
    }
    all
}

fn tags(index: &Index, file: &Path) -> Vec<String> {
    index.tags_of(file).map(str::to_owned).collect()
}

/// A file renamed or moved to another folder keeps its tags, this run and the next.
#[test]
fn tags_follow_a_renamed_file() {
    let (root, store) = folder("renamed");
    let eagle = root.join("eagle.stl");
    std::fs::write(&eagle, b"solid eagle").unwrap();
    let mut index = Index::load_in_settings(Some(store.clone()), None);
    read(&mut index, &root);
    index.add_tag(std::slice::from_ref(&eagle), "bird").unwrap();
    std::fs::create_dir(root.join("birds")).unwrap();
    let moved = root.join("birds/0330. Eagle.stl");
    std::fs::rename(&eagle, &moved).unwrap();
    read(&mut index, &root);
    assert_eq!(tags(&index, &moved), ["bird"]);
    assert!(!index.knows(&eagle));
    index.save_learnt(true).unwrap();
    let index = Index::load_in_settings(Some(store), None);
    assert_eq!(tags(&index, &moved), ["bird"]);
    tidy(&root);
}

/// Tags given before a file is fingerprinted wait for it, then go onto its record, so they
/// follow it too.
#[test]
fn tags_given_before_fingerprinting_wait() {
    let (root, store) = folder("waiting");
    let eagle = root.join("eagle.stl");
    std::fs::write(&eagle, b"solid eagle").unwrap();
    let mut index = Index::load_in_settings(Some(store), None);
    index.add_tag(std::slice::from_ref(&eagle), "bird").unwrap();
    assert_eq!(tags(&index, &eagle), ["bird"]);
    read(&mut index, &root);
    assert!(index.saved.waiting.is_empty());
    let renamed = root.join("bald eagle.stl");
    std::fs::rename(&eagle, &renamed).unwrap();
    read(&mut index, &root);
    assert_eq!(tags(&index, &renamed), ["bird"]);
    tidy(&root);
}

/// A file saved again with new contents keeps its tags; the old contents' record goes.
#[test]
fn a_changed_file_keeps_its_tags() {
    let (root, store) = folder("changed");
    let sign = root.join("sign.svg");
    std::fs::write(&sign, b"<svg/>").unwrap();
    let mut index = Index::load_in_settings(Some(store), None);
    read(&mut index, &root);
    index
        .add_tag(std::slice::from_ref(&sign), "lettering")
        .unwrap();
    std::fs::write(&sign, b"<svg><text>Welcome</text></svg>").unwrap();
    read(&mut index, &root);
    assert_eq!(tags(&index, &sign), ["lettering"]);
    assert_eq!(index.saved.records.len(), 1);
    tidy(&root);
}

/// Copies share one record: deleting one copy keeps the other's tags.
#[test]
fn copies_share_their_tags() {
    let (root, store) = folder("copies");
    let (a, b) = (root.join("skull.stl"), root.join("skull_1.stl"));
    std::fs::write(&a, b"solid skull").unwrap();
    std::fs::write(&b, b"solid skull").unwrap();
    let mut index = Index::load_in_settings(Some(store), None);
    read(&mut index, &root);
    index.add_tag(std::slice::from_ref(&a), "skull").unwrap();
    assert_eq!(tags(&index, &b), ["skull"]);
    std::fs::remove_file(&a).unwrap();
    index.forget(std::slice::from_ref(&a)).unwrap();
    assert_eq!(tags(&index, &b), ["skull"]);
    std::fs::remove_file(&b).unwrap();
    index.forget(std::slice::from_ref(&b)).unwrap();
    assert!(index.saved.records.is_empty());
    tidy(&root);
}

/// A file gone from a folder read in full loses its path, but its record (tags, where it was
/// last seen) stays; in a folder not read (a share not reached) it is left alone.
#[test]
fn a_file_gone_keeps_its_record() {
    let (root, store) = folder("gone");
    let eagle = root.join("eagle.stl");
    std::fs::write(&eagle, b"solid eagle").unwrap();
    let mut index = Index::load_in_settings(Some(store), None);
    read(&mut index, &root);
    index.add_tag(std::slice::from_ref(&eagle), "bird").unwrap();
    let roots = [root.clone()];
    index.listed(&[], &[], &roots);
    assert!(index.knows(&eagle));
    index.listed(&[], &roots, &roots);
    assert!(!index.knows(&eagle));
    let record = index.saved.records.values().next().unwrap();
    assert_eq!(
        (record.path.as_path(), record.tags.len()),
        (eagle.as_path(), 1)
    );
    tidy(&root);
}

/// A file that can't be read isn't asked for again until it changes.
#[test]
fn unreadable_files_wait_for_a_change() {
    let (root, store) = folder("unreadable");
    let file = root.join("locked.stl");
    let mut index = Index::load_in_settings(Some(store), None);
    let was = Seen {
        size: 5,
        modified: 1,
    };
    index.learn(&file, was, None, None);
    let roots = [root.clone()];
    let asked = index.listed(&[(file.clone(), Some(was))], &roots, &roots);
    assert_eq!(asked, []);
    let now = Seen {
        size: 6,
        modified: 2,
    };
    assert_eq!(
        index.listed(&[(file.clone(), Some(now))], &roots, &roots),
        [(file, now)]
    );
    tidy(&root);
}

/// The tags kept by path before there was an index move over the first time, a share's
/// ones by its location (not the mount they were given under); the old file stays.
#[test]
fn tags_kept_by_path_move_over() {
    let (root, store) = folder("old");
    let eagle = root.join("eagle.stl");
    std::fs::write(&eagle, b"solid eagle").unwrap();
    let old = root.parent().unwrap().join("library-tags.json");
    let mount = "/run/user/1000/kio-fuse-AAAAAA/smb/nas/STL/skull.stl";
    let kept = BTreeMap::from([(eagle.clone(), ["bird"]), (PathBuf::from(mount), ["skull"])]);
    std::fs::write(&old, serde_json::to_vec(&kept).unwrap()).unwrap();
    let mut index = Index::load_in_settings(Some(store.clone()), Some(&old));
    let later = PathBuf::from("/run/user/1000/kio-fuse-BBBBBB/smb/nas/STL/skull.stl");
    assert_eq!(tags(&index, &later), ["skull"]);
    read(&mut index, &root);
    assert_eq!(tags(&index, &eagle), ["bird"]);
    index.save_learnt(true).unwrap();
    assert!(old.exists());
    // moved over once: the index is read from now on
    std::fs::write(&old, b"{}").unwrap();
    assert_eq!(
        tags(&Index::load_in_settings(Some(store), Some(&old)), &eagle),
        ["bird"]
    );
    tidy(&root);
}

/// Kept in each library folder, two computers share tags: each writes only its own file,
/// paths in it are kept from the library folder (so it reads the same wherever the share is
/// mounted), and the later change to a file's tags wins.
#[test]
fn shared_between_computers() {
    let (root, store) = folder("shared");
    let eagle = root.join("birds/eagle.stl");
    std::fs::create_dir(root.join("birds")).unwrap();
    std::fs::write(&eagle, b"solid eagle").unwrap();
    let mut here = Index::load_in_settings(Some(store.clone()), None);
    here.move_to(IndexPlace::Folders).unwrap();
    read(&mut here, &root);
    here.add_tag(std::slice::from_ref(&eagle), "bird").unwrap();
    let own = shared::own_file(&root);
    let written = std::fs::read_to_string(&own).unwrap();
    assert!(written.contains("\"birds/eagle.stl\""), "{written}");
    let settings: Saved = serde_json::from_slice(&std::fs::read(&store).unwrap()).unwrap();
    assert_eq!(
        settings,
        Saved::default(),
        "all of it is in the library folder"
    );

    // another computer, with the share mounted elsewhere
    let elsewhere = root.parent().unwrap().join("mounted elsewhere");
    std::fs::create_dir_all(elsewhere.join(shared::FOLDER)).unwrap();
    let theirs = elsewhere.join(shared::FOLDER).join("other-computer.json");
    std::fs::copy(&own, &theirs).unwrap();
    let mut there = Index {
        place: IndexPlace::Folders,
        ..Index::default()
    };
    let roots = [elsewhere.clone()];
    there.take_shared(shared::read_changed(&roots, &there.read));
    let their_eagle = elsewhere.join("birds/eagle.stl");
    assert_eq!(tags(&there, &their_eagle), ["bird"]);
    assert!(
        shared::read_changed(&roots, &there.read).is_empty(),
        "read once"
    );

    // they change it later: that wins here
    std::thread::sleep(Duration::from_millis(5));
    there
        .remove_tag(std::slice::from_ref(&their_eagle), "bird")
        .unwrap();
    there
        .add_tag(std::slice::from_ref(&their_eagle), "eagle")
        .unwrap();
    let mut changed = Saved::default();
    for (fingerprint, record) in &there.saved.records {
        let mut record = record.clone();
        record.path = shared::relative(&elsewhere, &record.path).unwrap();
        changed.records.insert(fingerprint.clone(), record);
    }
    let theirs_here = root.join(shared::FOLDER).join("other-computer.json");
    std::fs::write(&theirs_here, serde_json::to_vec(&changed).unwrap()).unwrap();
    here.take_shared(shared::read_changed(
        std::slice::from_ref(&root),
        &here.read,
    ));
    assert_eq!(tags(&here, &eagle), ["eagle"]);
    tidy(&root);
}

/// A library folder that isn't there (or can't be written to) keeps its part of the index
/// in the settings folder instead.
#[test]
fn a_folder_not_written_keeps_it_in_settings() {
    let (root, store) = folder("unwritten");
    let missing = root.join("not there");
    let file = missing.join("eagle.stl");
    let mut index = Index::load_in_settings(Some(store.clone()), None);
    index.move_to(IndexPlace::Folders).unwrap();
    index.listed(&[], &[], &[missing]);
    index.learn(
        &file,
        Seen {
            size: 1,
            modified: 1,
        },
        fingerprint::of(&store).ok(),
        None,
    );
    index.add_tag(std::slice::from_ref(&file), "bird").unwrap();
    let settings: Saved = serde_json::from_slice(&std::fs::read(&store).unwrap()).unwrap();
    assert!(settings.files.contains_key(&file));
    tidy(&root);
}

/// Paths kept from a library folder use `/` and come back as they were.
#[test]
fn relative_paths() {
    let root = Path::new("/mnt/nas/STL");
    let file = root.join("birds").join("eagle.stl");
    let kept = shared::relative(root, &file).unwrap();
    assert_eq!(kept, Path::new("birds/eagle.stl"));
    assert_eq!(shared::absolute(root, &kept), file);
    assert_eq!(
        shared::relative(root, Path::new("/mnt/other/eagle.stl")),
        None
    );
}

/// Where tags are put in the tag tree by hand is the library's: written into the library
/// folder's sidecar (not the settings), read by another computer sharing it, and the later
/// change wins.
#[test]
fn families_are_kept_in_the_sidecar_and_shared() {
    let (root, store) = folder("families");
    std::fs::write(root.join("eagle.stl"), b"solid eagle").unwrap();
    let mut here = Index::load_in_settings(Some(store.clone()), None);
    here.move_to(IndexPlace::Folders).unwrap();
    read(&mut here, &root);
    here.put_in_family("eagle", "Gifts", true).unwrap();
    let written = std::fs::read_to_string(shared::own_file(&root)).unwrap();
    assert!(written.contains("\"Gifts\""), "{written}");
    let settings: Saved = serde_json::from_slice(&std::fs::read(&store).unwrap()).unwrap();
    assert!(settings.families.is_empty(), "not in the settings");

    // another computer sharing the folder sees it
    let mut there = Index {
        place: IndexPlace::Folders,
        ..Index::default()
    };
    let roots = [root.clone()];
    there.take_shared(shared::read_changed(&roots, &there.read));
    let eagle = crate::clipart::genus::places("eagle", there.families());
    assert!(eagle.contains(&"Gifts/eagle".to_owned()), "{eagle:?}");

    // they change it later: that wins here
    std::thread::sleep(Duration::from_millis(5));
    there.put_in_family("eagle", "Gifts", false).unwrap();
    let theirs = Saved {
        families: there.families().clone(),
        ..Saved::default()
    };
    let file = root.join(shared::FOLDER).join("other-computer.json");
    std::fs::write(&file, serde_json::to_vec(&theirs).unwrap()).unwrap();
    here.take_shared(shared::read_changed(&roots, &here.read));
    let eagle = crate::clipart::genus::places("eagle", here.families());
    assert!(!eagle.contains(&"Gifts/eagle".to_owned()), "{eagle:?}");
    tidy(&root);
}
