//! Add-ons: installed from the newest release of a GitHub repository, and updated the same
//! way when that repository publishes a newer one. Shared by every kind of add-on (tools
//! such as Depth, gadgets, content packs).
//!
//! A release of an add-on carries:
//! - `<anything>-<os>-<arch>.zip` (such as `depth-linux-x86_64.zip`) for each computer it
//!   runs on, or one `<anything>.zip` for every computer, holding `addon.toml` and the
//!   add-on's files;
//! - any large files the manifest lists under `downloads` (model weights, say), once for
//!   every computer;
//! - optionally `<file>.minisig` beside each, signed with PowerWhittle's release key. Those
//!   are "signed"; an add-on without signatures may still be installed, once the user has
//!   been warned. A signature that does not match refuses the install outright.
//!
//! An add-on is unpacked into `<add-ons folder>/<id>/`, beside `installed.json` saying where
//! it came from, so it can be updated later.

use crate::package;
use crate::release::{Asset, Release};
use powerwhittle_build_name::BuildName;
use semver::Version;
use serde::{Deserialize, Serialize};
use std::fs;
use std::io::Read as _;
use std::path::{Path, PathBuf};

/// The file in an add-on's folder that says where it came from.
pub const RECORD: &str = "installed.json";
/// The manifest at the top of an add-on's download.
pub const MANIFEST: &str = "addon.toml";

/// An add-on PowerWhittle offers by name, its repository filled in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Official {
    pub id: &'static str,
    pub name: &'static str,
    /// What it does, in a sentence.
    pub about: &'static str,
    pub repo: &'static str,
}

/// The add-ons listed in the Add-ons window.
pub const OFFICIAL: &[Official] = &[
    Official {
        id: "depth",
        name: "Depth (Relief from Photo)",
        about: "Estimates how far away each part of a photo is, so Relief from Photo can \
                carve it. About 100 MB.",
        repo: "Power-Whittle/PowerWhittle-Depth",
    },
    Official {
        id: "borders",
        name: "Borders (Generate Border)",
        about: "Makes repeating picture-frame borders in nine styles with your own Google \
                key, for Generate Border. About 5 MB.",
        repo: "Power-Whittle/PowerWhittle-Borders",
    },
    Official {
        id: "icons-3d",
        name: "3D Icons",
        about: "Every button and picture drawn in 3D, face-on or angled. Pick it in Edit ▸ \
                Options ▸ Icons; anything it lacks keeps its flat icon.",
        repo: "Power-Whittle/PowerWhittle-Icons-3D",
    },
    Official {
        id: "clo",
        name: "Cut List Optimizer",
        about: "Plans how your pieces come out of sheets and boards, on the table saw and on \
                the CNC, with a printed breakdown. About 1 MB.",
        repo: "Power-Whittle/CLO",
    },
    Official {
        id: "adv-lib-tag",
        name: "ADV-Lib and Tag",
        about: "Looks at the pictures of your Library's files and suggests tags for what they \
                show, and finds files by meaning: search \"snowman\" and untagged snowmen show \
                up. Works offline. About 800 MB.",
        repo: "Power-Whittle/PowerWhittle-ADV-Lib-and-Tag",
    },
];

/// The repository every language pack is published on: each release carries one
/// `language-<code>.zip` per language (and its signature), each installed on its own.
pub const TRANSLATIONS: &str = "Power-Whittle/PowerWhittle-Translations";

/// Repositories known by more than one address, because they moved from `NoobyNull` to the
/// Power-Whittle organisation, then were renamed from CutCraft-* to PowerWhittle-*. Each list
/// is one repository: an add-on installed from any of its addresses is the same add-on, so it
/// keeps updating, and PowerWhittle's own add-ons stay its own. The address in [`OFFICIAL`] or
/// [`TRANSLATIONS`] is preferred ([`current_address`]); the others are asked, in order, only
/// while it has no release, so downloads work before and after each move ([`first_answer`]).
pub const SAME_REPOSITORY: &[&[&str]] = &[
    &[
        "Power-Whittle/PowerWhittle-Depth",
        "Power-Whittle/CutCraft-Depth",
        "NoobyNull/CutCraft-Depth",
    ],
    &[
        "Power-Whittle/PowerWhittle-Borders",
        "Power-Whittle/CutCraft-Borders",
    ],
    &[
        "Power-Whittle/PowerWhittle-Icons-3D",
        "Power-Whittle/CutCraft-Icons-3D",
    ],
    &[
        "Power-Whittle/PowerWhittle-Translations",
        "Power-Whittle/CutCraft-Translations",
        "NoobyNull/CutCraft-Translations",
    ],
];

/// The addresses `repo` is known by, itself included.
fn addresses_of(repo: &Repo) -> Vec<Repo> {
    let full = repo.to_string();
    SAME_REPOSITORY
        .iter()
        .find(|group| group.iter().any(|a| a.eq_ignore_ascii_case(&full)))
        .map_or_else(
            || vec![repo.clone()],
            |group| group.iter().filter_map(|a| Repo::parse(a).ok()).collect(),
        )
}

/// Whether `a` and `b` are one repository: the same address (in any case), or two addresses
/// of a repository that moved.
pub fn same_home(a: &Repo, b: &Repo) -> bool {
    let same = |a: &Repo, b: &Repo| {
        a.owner.eq_ignore_ascii_case(&b.owner) && a.name.eq_ignore_ascii_case(&b.name)
    };
    addresses_of(a).iter().any(|x| same(x, b))
}

/// The address PowerWhittle downloads `repo`'s add-ons from now: for a repository that moved,
/// the one in [`OFFICIAL`] or [`TRANSLATIONS`]; any other is itself.
pub fn current_address(repo: &Repo) -> Repo {
    let now: Vec<&str> = OFFICIAL
        .iter()
        .map(|a| a.repo)
        .chain([TRANSLATIONS])
        .collect();
    addresses_of(repo)
        .into_iter()
        .find(|a| now.iter().any(|n| n.eq_ignore_ascii_case(&a.to_string())))
        .unwrap_or_else(|| repo.clone())
}

/// Asks `get` for `url` at `repo`'s preferred address, then at each of its other addresses
/// while the answer is that there is no such release or repository, and gives back the
/// address that answered with what it said. Any other failure (offline, too many checks)
/// is said at once.
fn first_answer(
    repo: &Repo,
    url: &dyn Fn(&Repo) -> String,
    get: &dyn Fn(&str) -> Result<String, String>,
) -> Result<(Repo, String), String> {
    let preferred = current_address(repo);
    let mut tries = vec![preferred.clone()];
    tries.extend(addresses_of(repo).into_iter().filter(|a| *a != preferred));
    let mut last = None;
    for address in tries {
        match get(&url(&address)) {
            Ok(text) => return Ok((address, text)),
            Err(e) if e.contains("no releases") => last = Some(e),
            Err(e) => return Err(e),
        }
    }
    Err(last.unwrap_or_default())
}

/// Where to report a wrong or missing word in a language pack from `repo`: its GitHub
/// Issues. Language packs are community supported, so their translators answer there, not
/// PowerWhittle.
pub fn wording_issues(repo: &Repo) -> String {
    format!("https://github.com/{repo}/issues")
}

/// The zip a language's pack is in, on [`TRANSLATIONS`]' releases.
pub fn language_zip(code: &str) -> String {
    format!("language-{code}.zip")
}

/// The languages `release` (of [`TRANSLATIONS`]) has a pack for, by code, sorted.
pub fn languages_in(release: &Release) -> Vec<String> {
    let mut codes: Vec<String> = release
        .assets
        .iter()
        .filter_map(|a| a.name.strip_prefix("language-")?.strip_suffix(".zip"))
        .filter(|code| !code.is_empty())
        .map(str::to_owned)
        .collect();
    codes.sort();
    codes
}

/// Asks GitHub which languages [`TRANSLATIONS`]' newest release has packs for.
pub fn languages_offered() -> Result<Vec<String>, String> {
    let repo = Repo::parse(TRANSLATIONS)?;
    let (_, json) = first_answer(&repo, &Repo::latest_url, &crate::get_text).map_err(|e| {
        if e.contains("no releases") {
            "No language packs are published yet.".to_owned()
        } else {
            e
        }
    })?;
    Ok(languages_in(&Release::parse(&json)?))
}

/// A GitHub repository, `owner/name`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Repo {
    pub owner: String,
    pub name: String,
}

impl Repo {
    /// `owner/name`, or a GitHub link to the repository or any page in it.
    pub fn parse(text: &str) -> Result<Self, String> {
        let text = text.trim().trim_end_matches('/');
        let (rest, link) = ["https://", "http://"]
            .iter()
            .find_map(|scheme| text.strip_prefix(scheme))
            .map_or((text, false), |rest| (rest, true));
        let rest = rest.strip_prefix("www.").unwrap_or(rest);
        let path = match rest.strip_prefix("github.com/") {
            Some(path) => Some(path),
            // a link must be to GitHub
            None if link => None,
            None => Some(rest),
        };
        let mut parts = path.into_iter().flat_map(|p| p.split('/'));
        let (owner, name) = (parts.next().unwrap_or(""), parts.next().unwrap_or(""));
        let name = name.strip_suffix(".git").unwrap_or(name);
        let fine = |s: &str| {
            !s.is_empty()
                && !s.starts_with('.')
                && s.chars()
                    .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.'))
        };
        if fine(owner) && fine(name) {
            Ok(Self {
                owner: owner.to_owned(),
                name: name.to_owned(),
            })
        } else {
            Err(format!(
                "\"{text}\" is not a GitHub repository. Type it as owner/name, such as \
                 Power-Whittle/PowerWhittle-Depth, or paste its GitHub link."
            ))
        }
    }

    /// The API address of its release tagged `tag`.
    pub fn tag_url(&self, tag: &str) -> String {
        format!(
            "https://api.github.com/repos/{}/{}/releases/tags/{tag}",
            self.owner, self.name
        )
    }

    /// The API address of its newest release.
    pub fn latest_url(&self) -> String {
        format!(
            "https://api.github.com/repos/{}/{}/releases/latest",
            self.owner, self.name
        )
    }
}

impl std::fmt::Display for Repo {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}/{}", self.owner, self.name)
    }
}

/// An add-on's `addon.toml`.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct Manifest {
    /// Its folder's name: lower-case letters, digits, `-` and `_`.
    pub id: String,
    pub name: String,
    /// `tool`, `gadget`, `language`, `icons` or `content`.
    pub kind: String,
    pub version: String,
    /// The PowerWhittle versions it works with, such as `>=0.5.0`.
    #[serde(default)]
    pub needs_cutcraft: Option<String>,
    /// Its program, for a tool (`.exe` is added on Windows), made runnable on install.
    #[serde(default)]
    pub program: Option<String>,
    /// Files fetched from the same release beside the zip, once for every computer.
    #[serde(default)]
    pub downloads: Vec<String>,
    /// Files of the same release fetched only when the person asks for them (see
    /// [`fetch_optional`]), such as a larger model; an update keeps them while the release
    /// still carries the same file.
    #[serde(default)]
    pub optional: Vec<String>,
    /// Gadget add-ons only: the web hosts its gadgets may fetch from over https, such as
    /// `relay.example.com`. Empty: no web at all. (Showing the list before installing is
    /// planned, issue #587.)
    #[serde(default)]
    pub network: Vec<String>,
    /// For a language pack (kind `language`): the language its `.ftl` files are in, such as
    /// `ru` or `pt-BR`.
    #[serde(default)]
    pub language: Option<String>,
    /// For a language pack: the volunteers who wrote and keep up its words, as they want
    /// to be named. Language packs are official (checked and signed) but community
    /// supported, so the Add-ons window and Options credit them.
    #[serde(default)]
    pub translators: Vec<String>,
    /// For an icon theme (kind `icons`): the sets of icons it brings, each a folder of the
    /// add-on laid out like PowerWhittle's own icons, offered by name in Edit ▸ Options ▸ Icons.
    #[serde(default)]
    pub icon_sets: Vec<IconSet>,
}

/// One set of icons an icon theme brings.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct IconSet {
    /// Its folder in the add-on, also what Options keeps to remember it.
    pub folder: String,
    /// What Options ▸ Icons calls it.
    pub name: String,
}

impl Manifest {
    pub fn parse(text: &str) -> Result<Self, String> {
        let mut m: Self =
            toml::from_str(text).map_err(|e| format!("the add-on's {MANIFEST} is broken: {e}"))?;
        m.translators = (m.translators.iter())
            .map(|n| n.trim().to_owned())
            .filter(|n| !n.is_empty())
            .collect();
        let id_fine = !m.id.is_empty()
            && m.id
                .chars()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || matches!(c, '-' | '_'));
        if !id_fine {
            return Err(format!("the add-on's id \"{}\" is not a folder name", m.id));
        }
        if let Some(name) = m
            .downloads
            .iter()
            .chain(&m.optional)
            .chain(&m.program)
            .find(|d| !plain_name(d))
        {
            return Err(format!("the add-on asks for an odd file \"{name}\""));
        }
        if let Some(host) = m.network.iter().find(|h| !host_name(h)) {
            return Err(format!(
                "the add-on lists \"{host}\" as a web host; list host names only, such as \
                 relay.example.com"
            ));
        }
        if m.kind == "icons" && m.icon_sets.is_empty() {
            return Err(format!(
                "the icon theme \"{}\" lists no icon sets ([[icon_sets]] with a folder and a \
                 name)",
                m.id
            ));
        }
        if !m.icon_sets.is_empty() && m.kind != "icons" {
            return Err("only icon themes may list icon sets".to_owned());
        }
        if let Some(set) = m.icon_sets.iter().find(|s| !plain_name(&s.folder)) {
            return Err(format!(
                "the add-on asks for an odd folder \"{}\"",
                set.folder
            ));
        }
        if !m.network.is_empty() && m.kind != "gadget" {
            return Err("only gadget add-ons may list web hosts".to_owned());
        }
        if m.kind == "language" {
            let code = m.language.as_deref().unwrap_or_default();
            let fine = !code.is_empty()
                && code.split('-').all(|part| {
                    !part.is_empty() && part.chars().all(|c| c.is_ascii_alphanumeric())
                });
            if !fine {
                return Err(format!(
                    "the language pack \"{}\" does not say which language it is (language = \
                     \"ru\", say)",
                    m.id
                ));
            }
        }
        Ok(m)
    }

    /// Whether this PowerWhittle (`current`) is one it works with.
    pub fn suits(&self, current: &Version) -> Result<(), String> {
        let Some(needs) = &self.needs_cutcraft else {
            return Ok(());
        };
        let req = semver::VersionReq::parse(needs)
            .map_err(|_| format!("the add-on needs an odd PowerWhittle version \"{needs}\""))?;
        if req.matches(current) {
            Ok(())
        } else {
            let this = BuildName::of_version(&current.to_string()).text();
            Err(format!(
                "{} needs PowerWhittle {}; this is {this}. Update PowerWhittle first \
                 (Help ▸ Check for Updates).",
                self.name,
                needs_words(&req, needs)
            ))
        }
    }
}

/// What an add-on's `needs_cutcraft` asks for, in words: ">=2.0.0" or ">=2" is "Release 2 or
/// newer"; anything else is shown as written.
fn needs_words(req: &semver::VersionReq, written: &str) -> String {
    match req.comparators.as_slice() {
        [c] if c.op == semver::Op::GreaterEq
            && c.major >= 1
            && c.minor.unwrap_or(0) == 0
            && c.patch.unwrap_or(0) == 0
            && c.pre.is_empty() =>
        {
            format!("{} or newer", BuildName::Release(c.major).text())
        }
        _ => written.to_owned(),
    }
}

/// A file name with no folders in it.
/// A bare host name such as `relay.example.com`: no scheme, port, path or user name.
fn host_name(host: &str) -> bool {
    // a name, never a number like 10.0.0.1 or 256.0.0.1: no top-level name is all digits
    let numeric = host
        .rsplit('.')
        .next()
        .is_some_and(|last| last.chars().all(|c| c.is_ascii_digit()));
    host.len() <= 253
        && host.contains('.')
        && !numeric
        && host.split('.').all(|label| {
            !label.is_empty()
                && label.len() <= 63
                && !label.starts_with('-')
                && !label.ends_with('-')
                && label
                    .chars()
                    .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
        })
}

fn plain_name(name: &str) -> bool {
    !name.is_empty() && !name.contains(['/', '\\']) && name != "." && name != ".."
}

/// Where an installed add-on came from, kept in its folder as [`RECORD`].
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Record {
    pub repo: Repo,
    pub tag: String,
    pub version: String,
    pub signed: bool,
    /// The zip it came in, when its release holds several add-ons to pick from (a
    /// language pack on [`TRANSLATIONS`]): updates take the same one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub zip: Option<String>,
}

/// The installed add-on `id` in `addons`, if any: where it came from.
pub fn installed(addons: &Path, id: &str) -> Option<Record> {
    let text = fs::read_to_string(addons.join(id).join(RECORD)).ok()?;
    serde_json::from_str(&text).ok()
}

/// This computer's part of a download's name: `linux-x86_64` or `windows-x86_64`.
pub fn platform() -> String {
    format!("{}-{}", std::env::consts::OS, std::env::consts::ARCH)
}

/// A release of an add-on, ready to install here.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Offer {
    pub repo: Repo,
    pub release: Release,
    /// The zip for this computer.
    pub zip: Asset,
    /// Every file in the release has a signature beside it. Each is checked as it arrives.
    pub signed: bool,
    /// The zip asked for by name, of a release holding several add-ons; `None` for a
    /// release of one add-on, whose zip is the one for this computer.
    pub named: Option<String>,
}

impl Offer {
    /// What of `release` installs on `platform` (see [`platform`]).
    pub fn from_release(repo: Repo, release: Release, platform: &str) -> Result<Self, String> {
        Self::pick(repo, release, platform, None)
    }

    /// What of `release` installs on `platform`: the zip called `named` when given (one of
    /// the add-ons a release holds several of), else the one for this computer.
    pub fn pick(
        repo: Repo,
        release: Release,
        platform: &str,
        named: Option<&str>,
    ) -> Result<Self, String> {
        const OTHERS: [&str; 3] = ["-linux-", "-windows-", "-macos-"];
        if let Some(name) = named {
            let zip = release
                .assets
                .iter()
                .find(|a| a.name == name)
                .cloned()
                .ok_or_else(|| {
                    format!(
                        "{repo}'s newest release ({}) has no {name}. Look at {}.",
                        release.tag, release.page
                    )
                })?;
            let signed = release.signature_of(&zip).is_some();
            return Ok(Self {
                repo,
                release,
                zip,
                signed,
                named: Some(name.to_owned()),
            });
        }
        let zips = || {
            release
                .assets
                .iter()
                .filter(|a| a.name.to_ascii_lowercase().ends_with(".zip"))
        };
        let zip = zips()
            .find(|a| a.name.ends_with(&format!("-{platform}.zip")))
            .or_else(|| zips().find(|a| !OTHERS.iter().any(|o| a.name.contains(o))))
            .cloned()
            .ok_or_else(|| {
                format!(
                    "{repo}'s newest release ({}) has no add-on for this computer \
                     ({platform}). Ask its author, or look at {}.",
                    release.tag, release.page
                )
            })?;
        let signed = release
            .assets
            .iter()
            .filter(|a| !a.name.ends_with(".minisig"))
            .all(|a| release.signature_of(a).is_some());
        Ok(Self {
            repo,
            release,
            zip,
            signed,
            named: None,
        })
    }

    /// Whether this is newer than what `record` says is installed.
    pub fn is_newer_than(&self, record: &Record) -> bool {
        crate::release::version_of(&record.version).is_none_or(|v| self.release.version > v)
    }
}

/// What to say when GitHub has no release of `repo` (or no such repository). For an add-on
/// PowerWhittle offers by name, that only means it has not been published yet, so it says so
/// without blaming the person; for any other, it points at the likely typo.
pub fn no_release(repo: &Repo) -> String {
    let full = repo.to_string();
    let official = OFFICIAL
        .iter()
        .find(|a| Repo::parse(a.repo).is_ok_and(|r| same_home(&r, repo)));
    match official {
        Some(official) => format!(
            "The {} add-on is not available to download yet. Nothing is wrong on your \
             computer: try again after the next PowerWhittle update.",
            official.name
        ),
        None => format!(
            "GitHub has no release of {full} to install. Check its spelling, or ask its \
             author to publish a release."
        ),
    }
}

/// Asks GitHub for `repo`'s newest release, as an add-on for this computer, or as the zip
/// called `named` in it.
/// One of PowerWhittle's own add-ons that moved is asked for at its preferred address first.
pub fn find(repo: &Repo, named: Option<&str>) -> Result<Offer, String> {
    let (from, json) = first_answer(repo, &Repo::latest_url, &crate::get_text).map_err(|e| {
        if e.contains("no releases") {
            no_release(repo)
        } else {
            e
        }
    })?;
    Offer::pick(from, Release::parse(&json)?, &platform(), named)
}

/// The newest release of the installed add-on `id`, if it is newer.
pub fn update_for(addons: &Path, id: &str) -> Result<Option<Offer>, String> {
    let record = installed(addons, id).ok_or("that add-on is not installed")?;
    // from where PowerWhittle prefers it now, so one installed before a move moves too
    let offer = find(&record.repo, record.zip.as_deref())?;
    Ok(offer.is_newer_than(&record).then_some(offer))
}

/// Installs (or updates) `offer` into `addons`, telling `progress` the bytes downloaded of
/// the whole. The caller asks the user first when it is not signed. `usable` says whether
/// this PowerWhittle can use the add-on its manifest describes (its kind, say), or why not;
/// nothing is installed unless it can.
pub fn install(
    addons: &Path,
    offer: &Offer,
    usable: &dyn Fn(&Manifest) -> Result<(), String>,
    progress: &dyn Fn(u64, u64),
) -> Result<Manifest, String> {
    install_with(
        addons,
        offer,
        &crate::current_version(),
        crate::RELEASE_KEY,
        usable,
        &|asset, done| crate::download(asset, done),
        progress,
    )
}

type Fetch<'a> = dyn Fn(&Asset, &dyn Fn(u64)) -> Result<Vec<u8>, String> + 'a;

/// [`install`], with the PowerWhittle version, release key and downloader given.
fn install_with(
    addons: &Path,
    offer: &Offer,
    current: &Version,
    key: &str,
    usable: &dyn Fn(&Manifest) -> Result<(), String>,
    fetch: &Fetch<'_>,
    progress: &dyn Fn(u64, u64),
) -> Result<Manifest, String> {
    let release = &offer.release;
    let done_before = std::cell::Cell::new(0);
    let total = std::cell::Cell::new(offer.zip.size);
    // a file of the release, checked against GitHub's checksum and its signature if any
    let get = |asset: &Asset| -> Result<Vec<u8>, String> {
        let bytes = fetch(asset, &|done| {
            progress(done_before.get() + done, total.get());
        })?;
        done_before.set(done_before.get() + bytes.len() as u64);
        package::verify(&bytes, asset.digest.as_deref())?;
        if let Some(sig) = release.signature_of(asset) {
            let sig = String::from_utf8(fetch(sig, &|_| {})?)
                .map_err(|_| format!("{}'s signature is not text", asset.name))?;
            package::verify_signature(&bytes, &sig, key, &asset.name)?;
        }
        Ok(bytes)
    };

    let zip = get(&offer.zip)?;
    let mut archive = zip::ZipArchive::new(std::io::Cursor::new(&zip))
        .map_err(|e| format!("{} is not a readable .zip ({e})", offer.zip.name))?;
    let manifest = {
        let mut text = String::new();
        archive
            .by_name(MANIFEST)
            .map_err(|_| {
                format!(
                    "{} has no {MANIFEST}: it is not a PowerWhittle add-on",
                    offer.zip.name
                )
            })?
            // a manifest is a few lines; never read more than this of one
            .take(64 * 1024)
            .read_to_string(&mut text)
            .map_err(|e| format!("could not read the add-on's {MANIFEST} ({e})"))?;
        Manifest::parse(&text)?
    };
    manifest.suits(current)?;
    usable(&manifest)?;
    owns_its_id(addons, &manifest, &offer.repo)?;
    let downloads = manifest
        .downloads
        .iter()
        .map(|name| {
            release
                .assets
                .iter()
                .find(|a| a.name == *name)
                .ok_or_else(|| format!("the release has no {name}, which the add-on needs"))
        })
        .collect::<Result<Vec<_>, _>>()?;
    total.set(offer.zip.size + downloads.iter().map(|a| a.size).sum::<u64>());
    // official only when every file it brings is signed, not just its zip
    let signed = offer.signed && downloads.iter().all(|a| release.signature_of(a).is_some());

    // unpacked beside the old one, which stays in use until everything has arrived
    fs::create_dir_all(addons).map_err(|e| cannot(addons, &e))?;
    let staging = addons.join(format!(".{}.new", manifest.id));
    let _ = fs::remove_dir_all(&staging);
    let unpacked = (|| {
        unpack(&mut archive, &staging)?;
        for asset in downloads {
            let bytes = get(asset)?;
            fs::write(staging.join(&asset.name), bytes).map_err(|e| cannot(&staging, &e))?;
        }
        keep_optional(&addons.join(&manifest.id), &staging, &manifest, release);
        if let Some(program) = &manifest.program {
            runnable(&staging.join(format!("{program}{}", std::env::consts::EXE_SUFFIX)))?;
        }
        let record = Record {
            repo: offer.repo.clone(),
            tag: release.tag.clone(),
            version: release.version.to_string(),
            signed,
            zip: offer.named.clone(),
        };
        let json = serde_json::to_string_pretty(&record).map_err(|e| e.to_string())?;
        fs::write(staging.join(RECORD), json).map_err(|e| cannot(&staging, &e))
    })();
    if let Err(e) = unpacked {
        let _ = fs::remove_dir_all(&staging);
        return Err(e);
    }
    swap_in(&staging, &addons.join(&manifest.id))?;
    log::info!(
        "installed add-on {} {} from {}",
        manifest.id,
        release.tag,
        offer.repo
    );
    Ok(manifest)
}

/// Moves the optional files the person fetched from the add-on's folder (`old`) into its
/// new one (`staging`) when `release` carries the very same file; one it changed is left to
/// be fetched again.
fn keep_optional(old: &Path, staging: &Path, manifest: &Manifest, release: &Release) {
    for name in &manifest.optional {
        let (from, to) = (old.join(name), staging.join(name));
        let Some(asset) = release.assets.iter().find(|a| a.name == *name) else {
            continue;
        };
        let same = fs::metadata(&from).is_ok_and(|m| m.len() == asset.size)
            && fs::read(&from).is_ok_and(|b| package::verify(&b, asset.digest.as_deref()).is_ok());
        if same && fs::rename(&from, &to).is_err() {
            let _ = fs::copy(&from, &to);
        }
    }
}

/// Fetches `name`, one of the installed add-on `id`'s optional files, from the release it
/// was installed from, into its folder. Checked like every download; nothing is left
/// behind if it fails. `progress` hears (bytes so far, bytes in all).
pub fn fetch_optional(
    addons: &Path,
    id: &str,
    name: &str,
    progress: &dyn Fn(u64, u64),
) -> Result<(), String> {
    let record = installed(addons, id).ok_or("that add-on is not installed")?;
    let tag = |r: &Repo| r.tag_url(&record.tag);
    let (_, json) = first_answer(&record.repo, &tag, &crate::get_text)?;
    fetch_optional_with(
        addons,
        id,
        name,
        &Release::parse(&json)?,
        crate::RELEASE_KEY,
        &|asset, done| crate::download(asset, done),
        progress,
    )
}

/// [`fetch_optional`], with the release, release key and downloader given.
fn fetch_optional_with(
    addons: &Path,
    id: &str,
    name: &str,
    release: &Release,
    key: &str,
    fetch: &Fetch<'_>,
    progress: &dyn Fn(u64, u64),
) -> Result<(), String> {
    let dir = addons.join(id);
    let manifest = fs::read_to_string(dir.join(MANIFEST))
        .map_err(|_| "that add-on is not installed".to_string())
        .and_then(|text| Manifest::parse(&text))?;
    if !manifest.optional.iter().any(|o| o == name) {
        return Err(format!("{} has no optional {name}", manifest.name));
    }
    let asset = release
        .assets
        .iter()
        .find(|a| a.name == name)
        .ok_or_else(|| format!("the add-on's release has no {name}"))?;
    let bytes = fetch(asset, &|done| progress(done, asset.size))?;
    package::verify(&bytes, asset.digest.as_deref())?;
    if let Some(sig) = release.signature_of(asset) {
        let sig = String::from_utf8(fetch(sig, &|_| {})?)
            .map_err(|_| format!("{name}'s signature is not text"))?;
        package::verify_signature(&bytes, &sig, key, name)?;
    }
    // written beside, then put in place whole: never a half file under its real name
    let part = dir.join(format!(".{name}.part"));
    let written = fs::write(&part, bytes).and_then(|()| fs::rename(&part, dir.join(name)));
    if let Err(e) = written {
        let _ = fs::remove_file(&part);
        return Err(cannot(&dir, &e));
    }
    log::info!("fetched {name} for add-on {id} ({})", release.tag);
    Ok(())
}

/// Whether `repo`'s add-on may go in the folder its manifest names: never in place of one
/// of PowerWhittle's own add-ons (which come only from their own repositories), nor of an
/// add-on installed from another repository. An update from the same repository may, at
/// any of its addresses ([`same_home`]).
fn owns_its_id(addons: &Path, manifest: &Manifest, repo: &Repo) -> Result<(), String> {
    if let Some(own) = OFFICIAL.iter().find(|o| o.id == manifest.id)
        && Repo::parse(own.repo).is_ok_and(|r| !same_home(&r, repo))
    {
        return Err(format!(
            "Not installed: {repo}'s add-on uses the name \"{}\", which belongs to \
             PowerWhittle's own {} add-on from {}. Installing it would replace that one. Ask \
             {repo}'s maker to give it a name of its own",
            manifest.id, own.name, own.repo
        ));
    }
    if let Some(record) = installed(addons, &manifest.id)
        && !same_home(&record.repo, repo)
    {
        return Err(format!(
            "Not installed: {repo}'s add-on uses the name \"{}\", the same as the add-on \
             installed from {}. Installing it would replace that one. Remove that add-on \
             first if you want this one instead",
            manifest.id, record.repo
        ));
    }
    Ok(())
}

fn cannot(dir: &Path, e: &std::io::Error) -> String {
    format!("could not write the add-on to {} ({e})", dir.display())
}

/// Every file of `archive` into `dir`, keeping its folders; nothing outside `dir`.
fn unpack(
    archive: &mut zip::ZipArchive<std::io::Cursor<&Vec<u8>>>,
    dir: &Path,
) -> Result<(), String> {
    unpack_within(archive, dir, MAX_UNPACKED)
}

/// What an add-on's zip may unpack to in all; large files belong in `downloads`.
const MAX_UNPACKED: u64 = 1024 * 1024 * 1024;

/// [`unpack`], refusing a zip that unpacks to more than `limit` bytes (however small it is
/// packed), streamed to disk so nothing large is held in memory.
fn unpack_within(
    archive: &mut zip::ZipArchive<std::io::Cursor<&Vec<u8>>>,
    dir: &Path,
    limit: u64,
) -> Result<(), String> {
    let mut left = limit;
    for i in 0..archive.len() {
        let mut file = archive
            .by_index(i)
            .map_err(|e| format!("the add-on's .zip is damaged ({e})"))?;
        let Some(path) = file.enclosed_name() else {
            return Err(format!(
                "the add-on's .zip holds an odd path \"{}\"",
                String::from_utf8_lossy(file.name_raw())
            ));
        };
        let to = dir.join(path);
        if file.is_dir() {
            fs::create_dir_all(&to).map_err(|e| cannot(dir, &e))?;
            continue;
        }
        if let Some(parent) = to.parent() {
            fs::create_dir_all(parent).map_err(|e| cannot(dir, &e))?;
        }
        let mut out = fs::File::create(&to).map_err(|e| cannot(dir, &e))?;
        // one byte past what is left shows it would go over
        let written = std::io::copy(&mut (&mut file).take(left + 1), &mut out)
            .map_err(|e| format!("the add-on's .zip is damaged ({e})"))?;
        if written > left {
            return Err(format!(
                "the add-on's .zip unpacks to more than {} MB, so it is not installed",
                limit / (1024 * 1024)
            ));
        }
        left -= written;
    }
    Ok(())
}

/// Lets `program` run (on Windows every file may).
fn runnable(program: &Path) -> Result<(), String> {
    if !program.is_file() {
        return Err(format!(
            "the add-on has no {} for this computer",
            program.file_name().unwrap_or_default().to_string_lossy()
        ));
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt as _;
        fs::set_permissions(program, fs::Permissions::from_mode(0o755))
            .map_err(|e| cannot(program, &e))?;
    }
    Ok(())
}

/// Puts `staging` at `target`, the old add-on (if any) moved aside first and removed after.
fn swap_in(staging: &Path, target: &Path) -> Result<(), String> {
    let old: PathBuf = {
        let mut name = target.file_name().unwrap_or_default().to_os_string();
        name.push(".old");
        target.with_file_name(format!(".{}", name.to_string_lossy()))
    };
    let _ = fs::remove_dir_all(&old);
    let had = target.exists();
    if had {
        fs::rename(target, &old).map_err(|e| {
            format!(
                "could not replace the add-on in {} ({e}). Close anything using it and try \
                 again.",
                target.display()
            )
        })?;
    }
    if let Err(e) = fs::rename(staging, target) {
        if had {
            let _ = fs::rename(&old, target);
        }
        return Err(cannot(target, &e));
    }
    let _ = fs::remove_dir_all(&old);
    Ok(())
}

/// Removes the installed add-on `id`.
pub fn remove(addons: &Path, id: &str) -> Result<(), String> {
    if !plain_name(id) {
        return Err(format!("\"{id}\" is not an add-on"));
    }
    fs::remove_dir_all(addons.join(id))
        .map_err(|e| format!("could not remove the add-on ({e}). Close anything using it."))
}

#[cfg(test)]
mod tests;
