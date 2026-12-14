//! The add-on tests: reading repositories and manifests, installing, updating and refusing.

use super::*;
use std::collections::HashMap;
use std::io::Write as _;

fn repo() -> Repo {
    Repo::parse("NoobyNull/CutCraft-Depth").unwrap()
}

#[test]
fn a_repository_reads_as_owner_and_name_or_a_link() {
    let want = repo();
    for text in [
        "NoobyNull/CutCraft-Depth",
        "  NoobyNull/CutCraft-Depth/ ",
        "https://github.com/NoobyNull/CutCraft-Depth",
        "https://www.github.com/NoobyNull/CutCraft-Depth.git",
        "github.com/NoobyNull/CutCraft-Depth/releases/tag/v0.1.0",
    ] {
        assert_eq!(Repo::parse(text), Ok(want.clone()), "{text}");
    }
    for bad in ["", "NoobyNull", "https://gitlab.com/a/b", "a b/c", "../x"] {
        let e = Repo::parse(bad).unwrap_err();
        assert!(e.contains("owner/name"), "{bad}: {e}");
    }
    assert_eq!(want.to_string(), "NoobyNull/CutCraft-Depth");
    assert!(
        want.latest_url()
            .ends_with("/repos/NoobyNull/CutCraft-Depth/releases/latest")
    );
    assert!(
        want.tag_url("v0.2.0")
            .ends_with("/repos/NoobyNull/CutCraft-Depth/releases/tags/v0.2.0")
    );
}

#[test]
fn a_gadget_add_on_lists_its_web_hosts_by_name_only() {
    let base = "id = \"daily\"\nname = \"Daily\"\nkind = \"gadget\"\nversion = \"0.1.0\"\n";
    let m = Manifest::parse(&format!(
        "{base}network = [\"relay.example.com\", \"drive.usercontent.google.com\"]"
    ))
    .unwrap();
    assert_eq!(
        m.network,
        ["relay.example.com", "drive.usercontent.google.com"]
    );
    assert_eq!(Manifest::parse(base).unwrap().network, Vec::<String>::new());
    for bad in [
        "https://relay.example.com",
        "relay.example.com:443",
        "relay.example.com/api",
        "me@relay.example.com",
        "localhost",
        "Relay.Example.com",
        "-bad.example.com",
        "256.0.0.1",
        "10.0.0.1",
        "",
    ] {
        let e = Manifest::parse(&format!("{base}network = [\"{bad}\"]")).unwrap_err();
        assert!(e.contains("host names only"), "{bad}: {e}");
    }
    let tool = base.replace("gadget", "tool");
    let e = Manifest::parse(&format!("{tool}network = [\"relay.example.com\"]")).unwrap_err();
    assert!(e.contains("only gadget add-ons"), "{e}");
}

#[test]
fn a_missing_release_explains_itself_in_plain_words() {
    // issue #567: the official Depth add-on had no release yet
    let official = repo();
    let e = no_release(&official);
    assert!(e.contains("Depth (Relief from Photo)"), "{e}");
    assert!(e.contains("not available to download yet"), "{e}");
    assert!(!e.contains("no such repository"), "{e}");
    // anyone else's repository: name it, and say what might be wrong
    let other = Repo::parse("someone/thing").unwrap();
    let e = no_release(&other);
    assert!(e.contains("someone/thing"), "{e}");
    assert!(e.contains("spelling"), "{e}");
}

fn sha(bytes: &[u8]) -> String {
    use sha2::Digest as _;
    use std::fmt::Write as _;
    sha2::Sha256::digest(bytes)
        .iter()
        .fold("sha256:".to_owned(), |mut s, b| {
            let _ = write!(s, "{b:02x}");
            s
        })
}

fn zip(files: &[(&str, &[u8])]) -> Vec<u8> {
    let mut z = zip::ZipWriter::new(std::io::Cursor::new(vec![]));
    for (path, data) in files {
        z.start_file(*path, zip::write::SimpleFileOptions::default())
            .unwrap();
        z.write_all(data).unwrap();
    }
    z.finish().unwrap().into_inner()
}

/// A release of `files`, each signed with `key` when there is one; the files by url.
struct Fake {
    release: Release,
    files: HashMap<String, Vec<u8>>,
    key: String,
}

fn fake(files: &[(&str, Vec<u8>)], signed: bool) -> Fake {
    let pair = minisign::KeyPair::generate_unencrypted_keypair().unwrap();
    let mut assets = vec![];
    let mut by_url = HashMap::new();
    let mut add = |name: String, bytes: Vec<u8>| {
        let url = format!("https://x/{name}");
        assets.push(Asset {
            name,
            url: url.clone(),
            size: bytes.len() as u64,
            digest: Some(sha(&bytes)),
        });
        by_url.insert(url, bytes);
    };
    for (name, bytes) in files {
        add((*name).to_owned(), bytes.clone());
        if signed {
            let sig = minisign::sign(
                Some(&pair.pk),
                &pair.sk,
                std::io::Cursor::new(bytes),
                Some(&format!("file:{name}")),
                None,
            )
            .unwrap();
            add(format!("{name}.minisig"), sig.to_string().into_bytes());
        }
    }
    Fake {
        release: Release {
            tag: "v0.2.0".into(),
            version: Version::new(0, 2, 0),
            notes: String::new(),
            page: "https://github.com/NoobyNull/CutCraft-Depth/releases/tag/v0.2.0".into(),
            assets,
        },
        files: by_url,
        key: pair.pk.to_box().unwrap().to_string(),
    }
}

impl Fake {
    fn install(&self, addons: &Path, platform: &str) -> Result<Manifest, String> {
        self.install_from(repo(), addons, platform)
    }

    fn install_from(&self, from: Repo, addons: &Path, platform: &str) -> Result<Manifest, String> {
        let offer = Offer::from_release(from, self.release.clone(), platform)?;
        install_with(
            addons,
            &offer,
            &Version::new(0, 6, 0),
            &self.key,
            &|m| {
                if m.kind == "theme" {
                    Err("PowerWhittle cannot use a theme".into())
                } else {
                    Ok(())
                }
            },
            &|asset, done| {
                let bytes = self.files[&asset.url].clone();
                done(bytes.len() as u64);
                Ok(bytes)
            },
            &|_, _| {},
        )
    }
}

const DEPTH: &str = r#"
        id = "depth"
        name = "Depth (Relief from Photo)"
        kind = "tool"
        version = "0.2.0"
        needs_cutcraft = ">=0.5.0"
        program = "cutcraft-depth"
        downloads = ["weights.safetensors"]
    "#;

fn program() -> String {
    format!("cutcraft-depth{}", std::env::consts::EXE_SUFFIX)
}

/// A computer that is not this one, whose zip a release also carries.
fn other_platform() -> &'static str {
    if platform() == "macos-aarch64" {
        "windows-x86_64"
    } else {
        "macos-aarch64"
    }
}

fn depth_release(signed: bool) -> Fake {
    let here = zip(&[
        ("addon.toml", DEPTH.as_bytes()),
        (&program(), b"the program"),
        ("README.md", b"readme"),
    ]);
    fake(
        &[
            (&format!("depth-{}.zip", platform()), here),
            (
                &format!("depth-{}.zip", other_platform()),
                b"another computer's".to_vec(),
            ),
            ("weights.safetensors", b"weights".to_vec()),
        ],
        signed,
    )
}

const DEPTH_WITH_LARGE: &str = r#"
        id = "depth"
        name = "Depth (Relief from Photo)"
        kind = "tool"
        version = "0.2.0"
        program = "cutcraft-depth"
        downloads = ["weights.safetensors"]
        optional = ["large.safetensors"]
    "#;

fn release_with_large(large: &[u8]) -> Fake {
    let here = zip(&[
        ("addon.toml", DEPTH_WITH_LARGE.as_bytes()),
        (&program(), b"the program"),
    ]);
    fake(
        &[
            (&format!("depth-{}.zip", platform()), here),
            ("weights.safetensors", b"weights".to_vec()),
            ("large.safetensors", large.to_vec()),
        ],
        false,
    )
}

impl Fake {
    fn fetch_optional(&self, addons: &Path, name: &str) -> Result<(), String> {
        fetch_optional_with(
            addons,
            "depth",
            name,
            &self.release,
            &self.key,
            &|asset, done| {
                let bytes = self.files[&asset.url].clone();
                done(bytes.len() as u64);
                Ok(bytes)
            },
            &|_, _| {},
        )
    }
}

#[test]
fn an_optional_file_comes_only_when_asked_for() {
    let addons = scratch("optional");
    let fake = release_with_large(b"large weights");
    fake.install(&addons, &platform()).unwrap();
    let large = addons.join("depth").join("large.safetensors");
    assert!(!large.exists(), "not part of the install");
    fake.fetch_optional(&addons, "large.safetensors").unwrap();
    assert_eq!(fs::read(&large).unwrap(), b"large weights");
    // only what the add-on lists as optional
    let e = fake.fetch_optional(&addons, "README.md").unwrap_err();
    assert!(e.contains("README.md"), "{e}");
    fs::remove_dir_all(addons).unwrap();
}

#[test]
fn an_optional_file_needs_the_add_on_installed() {
    let addons = scratch("optional-none");
    let fake = release_with_large(b"large weights");
    let e = fake
        .fetch_optional(&addons, "large.safetensors")
        .unwrap_err();
    assert!(e.contains("not installed"), "{e}");
}

#[test]
fn an_optional_file_that_does_not_check_out_is_not_kept() {
    let addons = scratch("optional-bad");
    let mut fake = release_with_large(b"large weights");
    fake.install(&addons, &platform()).unwrap();
    let asset = fake
        .release
        .assets
        .iter_mut()
        .find(|a| a.name == "large.safetensors")
        .unwrap();
    asset.digest = Some(sha(b"something else"));
    assert!(fake.fetch_optional(&addons, "large.safetensors").is_err());
    let dir = addons.join("depth");
    assert!(!dir.join("large.safetensors").exists());
    assert!(
        fs::read_dir(&dir).unwrap().all(|e| !e
            .unwrap()
            .file_name()
            .to_string_lossy()
            .contains("large")),
        "no part-file left behind"
    );
    fs::remove_dir_all(addons).unwrap();
}

#[test]
fn an_update_keeps_an_optional_file_unless_the_release_changed_it() {
    let addons = scratch("optional-update");
    let fake = release_with_large(b"large weights");
    fake.install(&addons, &platform()).unwrap();
    fake.fetch_optional(&addons, "large.safetensors").unwrap();
    let large = addons.join("depth").join("large.safetensors");
    // the same file in the new release: kept, not downloaded again
    fake.install(&addons, &platform()).unwrap();
    assert_eq!(fs::read(&large).unwrap(), b"large weights");
    // a new file: the old one is dropped, to be fetched again when wanted
    release_with_large(b"newer large weights")
        .install(&addons, &platform())
        .unwrap();
    assert!(!large.exists());
    fs::remove_dir_all(addons).unwrap();
}

fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("cut-craft-addon-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    dir
}

#[test]
fn installs_the_zip_for_this_computer_and_its_downloads() {
    let addons = scratch("install");
    let fake = depth_release(true);
    let manifest = fake.install(&addons, &platform()).unwrap();
    assert_eq!(manifest.id, "depth");
    let dir = addons.join("depth");
    assert_eq!(fs::read(dir.join(program())).unwrap(), b"the program");
    assert_eq!(
        fs::read(dir.join("weights.safetensors")).unwrap(),
        b"weights"
    );
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt as _;
        let mode = fs::metadata(dir.join(program()))
            .unwrap()
            .permissions()
            .mode();
        assert_eq!(mode & 0o111, 0o111, "runnable");
    }
    let record = installed(&addons, "depth").unwrap();
    assert_eq!(
        record,
        Record {
            repo: repo(),
            tag: "v0.2.0".into(),
            version: "0.2.0".into(),
            signed: true,
            zip: None,
        }
    );
    // nothing left over beside it
    let names: Vec<_> = fs::read_dir(&addons)
        .unwrap()
        .map(|e| e.unwrap().file_name())
        .collect();
    assert_eq!(names, ["depth"]);
    fs::remove_dir_all(addons).unwrap();
}

#[test]
fn a_download_without_its_signature_is_not_official() {
    let addons = scratch("unsigned-download");
    let mut fake = depth_release(true);
    fake.release
        .assets
        .retain(|a| a.name != "weights.safetensors.minisig");
    fake.install(&addons, &platform()).unwrap();
    assert!(!installed(&addons, "depth").unwrap().signed);
    fs::remove_dir_all(addons).unwrap();
}

#[test]
fn an_update_replaces_the_old_add_on_whole() {
    let addons = scratch("update");
    fs::create_dir_all(addons.join("depth")).unwrap();
    fs::write(addons.join("depth").join("stale.txt"), b"old").unwrap();
    depth_release(true).install(&addons, &platform()).unwrap();
    assert!(!addons.join("depth").join("stale.txt").exists());
    assert!(addons.join("depth").join(program()).is_file());
    remove(&addons, "depth").unwrap();
    assert!(!addons.join("depth").exists());
    fs::remove_dir_all(addons).unwrap();
}

#[test]
fn another_repository_s_add_on_never_takes_an_installed_or_official_add_on_s_place() {
    let fork = Repo::parse("someone/CutCraft-Depth-fork").unwrap();
    // PowerWhittle's own id comes only from its own repository
    let addons = scratch("fork");
    let e = depth_release(false)
        .install_from(fork.clone(), &addons, &platform())
        .unwrap_err();
    assert!(e.contains("Power-Whittle/PowerWhittle-Depth"), "{e}");
    assert!(installed(&addons, "depth").is_none());
    // installed from its repository, it is kept: the fork does not replace it
    depth_release(true).install(&addons, &platform()).unwrap();
    let e = depth_release(true)
        .install_from(fork, &addons, &platform())
        .unwrap_err();
    assert!(e.contains("someone/CutCraft-Depth-fork"), "{e}");
    assert_eq!(installed(&addons, "depth").unwrap().repo, repo());
    // the same repository again is an update, as before
    depth_release(true).install(&addons, &platform()).unwrap();
    fs::remove_dir_all(addons).unwrap();
}

#[test]
fn an_official_add_on_answers_to_its_old_and_new_address() {
    let r = |s: &str| Repo::parse(s).unwrap();
    for name in ["CutCraft-Depth", "CutCraft-Translations"] {
        let (old, new) = (
            r(&format!("NoobyNull/{name}")),
            r(&format!("Power-Whittle/{name}")),
        );
        assert!(same_home(&old, &new), "{name}");
        assert!(same_home(&new, &old), "{name}");
        assert!(same_home(
            &r(&format!("noobynull/{}", name.to_lowercase())),
            &new
        ));
        // both lead to the address PowerWhittle downloads it from now
        assert_eq!(current_address(&old), current_address(&new), "{name}");
    }
    assert_eq!(
        current_address(&repo()).to_string(),
        "Power-Whittle/PowerWhittle-Depth"
    );
    assert_eq!(
        current_address(&r("Power-Whittle/CutCraft-Translations")).to_string(),
        TRANSLATIONS
    );
    // anyone else's repository is only itself
    let fork = r("someone/CutCraft-Depth");
    assert!(!same_home(&fork, &repo()));
    assert!(!same_home(&r("Power-Whittle/CutCraft-Depth-fork"), &repo()));
    assert_eq!(current_address(&fork), fork);
}

#[test]
fn a_renamed_add_on_answers_to_its_cutcraft_and_powerwhittle_names() {
    // the CutCraft-* repositories are renamed PowerWhittle-*: the new name is downloaded
    // from, and an add-on installed from any old address is the same add-on
    let r = |s: &str| Repo::parse(s).unwrap();
    for (old_names, now) in [
        (
            &["NoobyNull/CutCraft-Depth", "Power-Whittle/CutCraft-Depth"][..],
            "Power-Whittle/PowerWhittle-Depth",
        ),
        (
            &["Power-Whittle/CutCraft-Borders"][..],
            "Power-Whittle/PowerWhittle-Borders",
        ),
        (
            &["Power-Whittle/CutCraft-Icons-3D"][..],
            "Power-Whittle/PowerWhittle-Icons-3D",
        ),
        (
            &[
                "NoobyNull/CutCraft-Translations",
                "Power-Whittle/CutCraft-Translations",
            ][..],
            "Power-Whittle/PowerWhittle-Translations",
        ),
    ] {
        assert!(
            OFFICIAL.iter().any(|a| a.repo == now) || TRANSLATIONS == now,
            "{now} is where it is downloaded from"
        );
        for old in old_names {
            assert!(same_home(&r(old), &r(now)), "{old}");
            assert_eq!(current_address(&r(old)).to_string(), now, "{old}");
        }
        // until the rename, the new name has nothing and the old name in Power-Whittle answers
        let before = |url: &str| {
            if url.contains("/Power-Whittle/CutCraft-") {
                Ok("old name".to_owned())
            } else {
                Err("GitHub has no releases of PowerWhittle yet".to_owned())
            }
        };
        let (answered, said) = first_answer(&r(now), &Repo::latest_url, &before).unwrap();
        assert_eq!(said, "old name", "{now}");
        assert!(
            answered.name.starts_with("CutCraft-"),
            "{now}: {answered:?}"
        );
    }
}

#[test]
fn a_moved_add_on_is_fetched_from_power_whittle_first_and_noobynull_until_it_moves() {
    let asked = std::cell::RefCell::new(Vec::new());
    let old = Repo::parse("NoobyNull/CutCraft-Depth").unwrap();
    let new = Repo::parse("Power-Whittle/PowerWhittle-Depth").unwrap();
    // before the move: Power-Whittle has nothing yet, so NoobyNull answers
    let before = |url: &str| {
        asked.borrow_mut().push(url.to_owned());
        if url.contains("/NoobyNull/") {
            Ok("old".to_owned())
        } else {
            Err("GitHub has no releases of PowerWhittle yet".to_owned())
        }
    };
    assert_eq!(
        first_answer(&old, &Repo::latest_url, &before).unwrap(),
        (old.clone(), "old".to_owned())
    );
    assert!(
        asked.borrow()[0].contains("/Power-Whittle/"),
        "{:?}",
        asked.borrow()
    );
    // after it: Power-Whittle answers, and NoobyNull is never asked
    asked.borrow_mut().clear();
    let after = |url: &str| {
        asked.borrow_mut().push(url.to_owned());
        Ok("new".to_owned())
    };
    assert_eq!(
        first_answer(&old, &Repo::latest_url, &after).unwrap(),
        (new.clone(), "new".to_owned())
    );
    assert_eq!(asked.borrow().len(), 1);
    // being offline is said at once, not hidden behind the other address
    asked.borrow_mut().clear();
    let offline = |url: &str| -> Result<String, String> {
        asked.borrow_mut().push(url.to_owned());
        Err("Could not reach GitHub".to_owned())
    };
    assert!(first_answer(&new, &Repo::latest_url, &offline).is_err());
    assert_eq!(asked.borrow().len(), 1);
    // anyone else's repository is asked only at its own address
    asked.borrow_mut().clear();
    let fork = Repo::parse("someone/fork").unwrap();
    let none = |url: &str| -> Result<String, String> {
        asked.borrow_mut().push(url.to_owned());
        Err("GitHub has no releases of PowerWhittle yet".to_owned())
    };
    assert!(first_answer(&fork, &Repo::latest_url, &none).is_err());
    assert_eq!(asked.borrow().len(), 1);
}

#[test]
fn every_moved_repository_has_one_address_cut_craft_uses_now() {
    let now: Vec<&str> = OFFICIAL
        .iter()
        .map(|a| a.repo)
        .chain([TRANSLATIONS])
        .collect();
    for group in SAME_REPOSITORY {
        let current = group
            .iter()
            .filter(|a| now.iter().any(|n| n.eq_ignore_ascii_case(a)))
            .count();
        assert_eq!(current, 1, "{group:?}");
        for a in *group {
            assert!(Repo::parse(a).is_ok(), "{a}");
        }
    }
}

#[test]
fn an_add_on_installed_from_the_old_address_updates_from_the_new_one() {
    let new = Repo::parse("Power-Whittle/CutCraft-Depth").unwrap();
    // installed before the move, from NoobyNull: the update comes from Power-Whittle
    let addons = scratch("moved");
    depth_release(true).install(&addons, &platform()).unwrap();
    depth_release(true)
        .install_from(new.clone(), &addons, &platform())
        .unwrap();
    // and the add-on now says where it came from: the new address
    assert_eq!(installed(&addons, "depth").unwrap().repo, new);
    // a fresh install from the new address is PowerWhittle's own add-on too
    fs::remove_dir_all(&addons).unwrap();
    depth_release(true)
        .install_from(new.clone(), &addons, &platform())
        .unwrap();
    // and a copy from the old address is still the same add-on
    depth_release(true).install(&addons, &platform()).unwrap();
    fs::remove_dir_all(addons).unwrap();
}

#[test]
fn a_language_pack_installed_from_the_old_address_updates_from_the_new_one() {
    let addons = scratch("moved-language");
    let old = Repo::parse("NoobyNull/CutCraft-Translations").unwrap();
    fs::create_dir_all(addons.join("language-ru")).unwrap();
    let record = Record {
        repo: old,
        tag: "v1.0.2".into(),
        version: "1.0.2".into(),
        signed: true,
        zip: Some(language_zip("ru")),
    };
    fs::write(
        addons.join("language-ru").join(RECORD),
        serde_json::to_string(&record).unwrap(),
    )
    .unwrap();
    let manifest = Manifest::parse(
            "id = \"language-ru\"\nname = \"Русский\"\nkind = \"language\"\nlanguage = \"ru\"\nversion = \"1.0.3\"\n",
        )
        .unwrap();
    let new = Repo::parse("Power-Whittle/CutCraft-Translations").unwrap();
    owns_its_id(&addons, &manifest, &new).unwrap();
    // someone else's repository still may not replace it
    let other = Repo::parse("someone/CutCraft-Translations").unwrap();
    assert!(owns_its_id(&addons, &manifest, &other).is_err());
    fs::remove_dir_all(addons).unwrap();
}

#[test]
fn an_icon_theme_lists_its_sets_as_plain_folders() {
    let base = "id = \"icons-3d\"\nname = \"3D Icons\"\nkind = \"icons\"\nversion = \"1.0.0\"\n";
    let m = Manifest::parse(&format!(
        "{base}[[icon_sets]]\nfolder = \"3d\"\nname = \"3D\"\n\
             [[icon_sets]]\nfolder = \"3d-angled\"\nname = \"3D (angled)\"\n"
    ))
    .unwrap();
    let folders: Vec<_> = m.icon_sets.iter().map(|s| s.folder.as_str()).collect();
    assert_eq!(folders, ["3d", "3d-angled"]);
    assert!(Manifest::parse(base).unwrap_err().contains("no icon sets"));
    let odd = format!("{base}[[icon_sets]]\nfolder = \"../x\"\nname = \"X\"\n");
    assert!(Manifest::parse(&odd).unwrap_err().contains("odd folder"));
    let tool = "id = \"x\"\nname = \"x\"\nkind = \"tool\"\nversion = \"1.0.0\"\n\
                    [[icon_sets]]\nfolder = \"a\"\nname = \"A\"\n";
    assert!(Manifest::parse(tool).is_err());
}

#[test]
fn a_language_pack_names_its_translators_and_where_to_report_wording() {
    let base = "id = \"language-ru\"\nname = \"Русский\"\nkind = \"language\"\n\
                    language = \"ru\"\nversion = \"1.0.0\"\n";
    let m = Manifest::parse(&format!("{base}translators = [\"Ivan\", \"Olga\"]")).unwrap();
    assert_eq!(m.translators, ["Ivan", "Olga"]);
    assert_eq!(
        Manifest::parse(base).unwrap().translators,
        Vec::<String>::new()
    );
    // blank names say nothing, so they are left out
    let m = Manifest::parse(&format!("{base}translators = [\" \", \"Ivan \"]")).unwrap();
    assert_eq!(m.translators, ["Ivan"]);
    let repo = Repo::parse("NoobyNull/CutCraft-Translations").unwrap();
    assert_eq!(
        wording_issues(&repo),
        "https://github.com/NoobyNull/CutCraft-Translations/issues"
    );
}

#[test]
fn an_unsigned_add_on_says_so_and_still_installs() {
    let addons = scratch("unsigned");
    let fake = depth_release(false);
    let offer = Offer::from_release(repo(), fake.release.clone(), &platform()).unwrap();
    assert!(!offer.signed);
    fake.install(&addons, &platform()).unwrap();
    assert!(!installed(&addons, "depth").unwrap().signed);
    fs::remove_dir_all(addons).unwrap();
}

#[test]
fn a_signature_that_does_not_match_refuses_it_and_keeps_the_old_one() {
    let addons = scratch("tampered");
    fs::create_dir_all(addons.join("depth")).unwrap();
    fs::write(addons.join("depth").join("keep.txt"), b"old").unwrap();
    let mut fake = depth_release(true);
    // the weights changed after signing (GitHub's checksum follows the new file)
    let weights = fake
        .release
        .assets
        .iter_mut()
        .find(|a| a.name == "weights.safetensors")
        .unwrap();
    weights.digest = Some(sha(b"other weights"));
    fake.files
        .insert(weights.url.clone(), b"other weights".to_vec());
    let e = fake.install(&addons, &platform()).unwrap_err();
    assert!(e.contains("does not match"), "{e}");
    assert!(
        addons.join("depth").join("keep.txt").exists(),
        "old one kept"
    );
    let names: Vec<_> = fs::read_dir(&addons)
        .unwrap()
        .map(|e| e.unwrap().file_name())
        .collect();
    assert_eq!(names, ["depth"], "no half-made add-on left");
    fs::remove_dir_all(addons).unwrap();
}

#[test]
fn a_damaged_download_is_refused() {
    let addons = scratch("damaged");
    let mut fake = depth_release(false);
    let zip = fake
        .release
        .assets
        .iter_mut()
        .find(|a| a.name.to_ascii_lowercase().ends_with(".zip"))
        .unwrap();
    zip.digest = Some(sha(b"something else"));
    let e = fake.install(&addons, &platform()).unwrap_err();
    assert!(e.contains("checksum"), "{e}");
    assert!(!addons.join("depth").exists());
}

#[test]
fn a_release_without_this_computer_s_zip_says_so() {
    let fake = depth_release(true);
    let e = Offer::from_release(repo(), fake.release, "freebsd-riscv64").unwrap_err();
    assert!(e.contains("no add-on for this computer"), "{e}");
    // one zip for every computer serves all of them
    let any = fake_one_zip();
    let offer = Offer::from_release(repo(), any.release, "freebsd-riscv64").unwrap();
    assert_eq!(offer.zip.name, "pack.zip");
}

fn fake_one_zip() -> Fake {
    let manifest = "id = \"pack\"\nname = \"Pack\"\nkind = \"content\"\nversion = \"1.0.0\"";
    fake(
        &[(
            "pack.zip",
            zip(&[("addon.toml", manifest.as_bytes()), ("a/b.svg", b"<svg/>")]),
        )],
        false,
    )
}

#[test]
fn a_zip_asked_for_by_name_is_the_one_offered_and_kept_for_updates() {
    let manifest = |code: &str| {
        format!(
            "id = \"language-{code}\"\nname = \"{code}\"\nkind = \"language\"\nversion = \
                 \"1.0.0\"\nlanguage = \"{code}\""
        )
    };
    let (ru, de) = (manifest("ru"), manifest("de"));
    let fake = fake(
        &[
            ("language-ru.zip", zip(&[("addon.toml", ru.as_bytes())])),
            ("language-de.zip", zip(&[("addon.toml", de.as_bytes())])),
        ],
        true,
    );
    assert_eq!(languages_in(&fake.release), ["de", "ru"]);
    let offer = Offer::pick(
        repo(),
        fake.release.clone(),
        "linux-x86_64",
        Some("language-ru.zip"),
    )
    .unwrap();
    assert_eq!(offer.zip.name, "language-ru.zip");
    assert_eq!(offer.named.as_deref(), Some("language-ru.zip"));
    assert!(offer.signed);
    let e = Offer::pick(
        repo(),
        fake.release,
        "linux-x86_64",
        Some("language-fr.zip"),
    )
    .unwrap_err();
    assert!(e.contains("has no language-fr.zip"), "{e}");
    assert_eq!(language_zip("pt-BR"), "language-pt-BR.zip");
}

#[test]
fn a_language_pack_says_which_language_it_is() {
    let base = "id = \"language-ru\"\nname = \"Русский\"\nkind = \"language\"\nversion = \"0.1.0\"";
    let m = Manifest::parse(&format!("{base}\nlanguage = \"ru\"")).unwrap();
    assert_eq!(m.language.as_deref(), Some("ru"));
    // a regional code keeps its capitals; the id, a folder name, is in lower case
    let pt = "id = \"language-pt-br\"\nname = \"Português (Brasil)\"\nkind = \"language\"\nversion \
                  = \"0.1.0\"\nlanguage = \"pt-BR\"";
    assert_eq!(
        Manifest::parse(pt).unwrap().language.as_deref(),
        Some("pt-BR")
    );
    for wrong in [
        "",
        "\nlanguage = \"\"",
        "\nlanguage = \"../ru\"",
        "\nlanguage = \"ru-\"",
    ] {
        let e = Manifest::parse(&format!("{base}{wrong}")).unwrap_err();
        assert!(e.contains("which language"), "{e}");
    }
}

#[test]
fn a_content_pack_keeps_its_folders() {
    let addons = scratch("pack");
    fake_one_zip().install(&addons, &platform()).unwrap();
    assert_eq!(
        fs::read(addons.join("pack").join("a").join("b.svg")).unwrap(),
        b"<svg/>"
    );
    fs::remove_dir_all(addons).unwrap();
}

#[test]
fn what_is_not_an_add_on_is_refused() {
    let addons = scratch("not");
    let no_manifest = fake(&[("x.zip", zip(&[("readme", b"hi")]))], false);
    let e = no_manifest.install(&addons, &platform()).unwrap_err();
    assert!(e.contains("not a PowerWhittle add-on"), "{e}");
    let escaping = "id = \"../x\"\nname = \"x\"\nkind = \"tool\"\nversion = \"1.0.0\"";
    assert!(
        Manifest::parse(escaping)
            .unwrap_err()
            .contains("not a folder name")
    );
    let sneaky = format!("{escaping}\ndownloads = [\"../../.bashrc\"]").replace("../x", "x");
    assert!(Manifest::parse(&sneaky).unwrap_err().contains("odd file"));
    assert!(!addons.exists() || fs::read_dir(&addons).unwrap().next().is_none());
    let _ = fs::remove_dir_all(addons);
}

#[test]
fn a_zip_that_unpacks_too_big_is_refused() {
    let big = zip(&[("a.bin", &[0_u8; 600][..]), ("b.bin", &[0_u8; 600][..])]);
    let mut archive = zip::ZipArchive::new(std::io::Cursor::new(&big)).unwrap();
    let dir = scratch("bomb");
    let e = unpack_within(&mut archive, &dir, 1000).unwrap_err();
    assert!(e.contains("unpacks to more than"), "{e}");
    let mut archive = zip::ZipArchive::new(std::io::Cursor::new(&big)).unwrap();
    assert_eq!(unpack_within(&mut archive, &dir, 1200), Ok(()));
    let _ = fs::remove_dir_all(dir);
}

#[test]
fn a_program_outside_the_add_on_is_refused() {
    let base = "id = \"x\"\nname = \"x\"\nkind = \"tool\"\nversion = \"1.0.0\"";
    for program in ["../../../../.ssh/id_rsa", "/etc/passwd", "a/b", "..", ""] {
        let m = format!("{base}\nprogram = \"{program}\"");
        let e = Manifest::parse(&m).unwrap_err();
        assert!(e.contains("odd file"), "{program}: {e}");
    }
}

#[test]
fn an_add_on_this_cut_craft_cannot_use_is_not_installed() {
    let addons = scratch("unusable");
    let manifest = "id = \"dark\"\nname = \"Dark\"\nkind = \"theme\"\nversion = \"1.0.0\"";
    let fake = fake(
        &[("dark.zip", zip(&[("addon.toml", manifest.as_bytes())]))],
        true,
    );
    let e = fake.install(&addons, &platform()).unwrap_err();
    assert!(e.contains("cannot use a theme"), "{e}");
    assert!(!addons.join("dark").exists());
    let _ = fs::remove_dir_all(addons);
}

#[test]
fn an_add_on_for_a_newer_cut_craft_waits_for_it() {
    let m = Manifest::parse(DEPTH).unwrap();
    assert_eq!(m.suits(&Version::new(0, 5, 3)), Ok(()));
    let e = m.suits(&Version::new(0, 4, 9)).unwrap_err();
    assert!(e.contains("needs PowerWhittle >=0.5.0"), "{e}");
}

#[test]
fn only_a_newer_release_is_an_update() {
    let offer = Offer::from_release(repo(), depth_release(true).release, &platform()).unwrap();
    let had = |version: &str| Record {
        repo: repo(),
        tag: format!("v{version}"),
        version: version.into(),
        signed: true,
        zip: None,
    };
    assert!(offer.is_newer_than(&had("0.1.0")));
    assert!(!offer.is_newer_than(&had("0.2.0")));
    assert!(!offer.is_newer_than(&had("0.3.0")));
}

#[test]
fn the_depth_add_on_s_manifest_reads() {
    let m = Manifest::parse(include_str!("../../../depth-addon/addon.toml")).unwrap();
    assert_eq!((m.id.as_str(), m.kind.as_str()), ("depth", "tool"));
    assert_eq!(m.program.as_deref(), Some("powerwhittle-depth"));
    assert_eq!(m.downloads, ["depth_anything_v2_vits.safetensors"]);
    assert_eq!(m.suits(&crate::current_version()), Ok(()));
}

#[test]
fn installs_older_than_release_4_are_told_to_update_before_the_renamed_depth_program() {
    // Release 4 is the first that finds the program as powerwhittle-depth
    let m = Manifest::parse(include_str!("../../../depth-addon/addon.toml")).unwrap();
    let refused = m.suits(&Version::new(3, 0, 0)).unwrap_err();
    assert!(refused.contains("Release 4 or newer"), "{refused}");
    assert_eq!(m.suits(&Version::new(4, 0, 0)), Ok(()));
}

#[test]
fn the_official_add_ons_name_their_repositories() {
    for a in OFFICIAL {
        assert!(Repo::parse(a.repo).is_ok(), "{}", a.repo);
    }
    assert!(OFFICIAL.iter().any(|a| a.id == "depth"));
    assert!(OFFICIAL.iter().any(|a| a.id == "borders"));
}
