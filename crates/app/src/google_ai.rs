//! The person's Google AI key, kept once for every tool that draws with Google (Generate
//! Border, and any module that `uses` it), in the computer's password store, never in a job,
//! a setting or a crash report; and the day's tally of pictures asked for, kept to the daily
//! limit set in Options ▸ Google AI.
//!
//! Google bills those pictures to the person's own Google account: there is no free
//! allowance for pictures, so the limit keeps a slip (Generate pressed again and again) from
//! running up a bill.

use chrono::{Datelike, NaiveDate};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

/// Where people get a key of their own.
pub const KEY_PAGE: &str = "https://aistudio.google.com/apikey";

/// Where the person's Google AI key is kept.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum KeyStore {
    /// The computer's password store (Windows Credential Manager, the macOS Keychain, the
    /// Linux Secret Service), falling back to `file` when it has none.
    System { file: Option<PathBuf> },
    /// Only this file: tests and the help's pictures, never the computer's own password
    /// store.
    File(PathBuf),
}

/// Where a key was kept, for the form to say.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kept {
    PasswordStore,
    PrivateFile,
}

const SERVICE: &str = "Cut Craft";
const ACCOUNT: &str = "Google AI Studio key";

impl KeyStore {
    /// The computer's password store, with a private file in PowerWhittle's settings folder
    /// if it has none.
    pub fn system() -> Self {
        Self::System {
            file: crate::files::config_dir().map(|d| d.join("google-key")),
        }
    }

    fn entry() -> Option<keyring::Entry> {
        keyring::Entry::new(SERVICE, ACCOUNT).ok()
    }

    fn file(&self) -> Option<&Path> {
        match self {
            Self::System { file } => file.as_deref(),
            Self::File(file) => Some(file),
        }
    }

    /// The key kept, if any.
    pub fn load(&self) -> Option<String> {
        if matches!(self, Self::System { .. })
            && let Some(key) = Self::entry().and_then(|e| e.get_password().ok())
            && !key.trim().is_empty()
        {
            powerwhittle_bug_report::logs::redact(&key);
            return Some(key.trim().to_owned());
        }
        let key = std::fs::read_to_string(self.file()?).ok()?;
        let key = key.trim();
        powerwhittle_bug_report::logs::redact(key);
        (!key.is_empty()).then(|| key.to_owned())
    }

    /// Keeps `key` (trimmed), in the password store when there is one.
    pub fn save(&self, key: &str) -> Result<Kept, String> {
        let key = key.trim();
        powerwhittle_bug_report::logs::redact(key);
        if key.is_empty() {
            return self.forget().map(|()| Kept::PasswordStore);
        }
        if matches!(self, Self::System { .. })
            && let Some(entry) = Self::entry()
            && entry.set_password(key).is_ok()
        {
            // only one copy: none left behind in a file from before
            if let Some(file) = self.file() {
                let _ = std::fs::remove_file(file);
            }
            return Ok(Kept::PasswordStore);
        }
        let file = self
            .file()
            .ok_or("this computer has nowhere to keep the key")?;
        write_private(file, key)?;
        Ok(Kept::PrivateFile)
    }

    /// Forgets the key, wherever it was kept.
    pub fn forget(&self) -> Result<(), String> {
        if matches!(self, Self::System { .. })
            && let Some(entry) = Self::entry()
        {
            let _ = entry.delete_credential();
        }
        match self.file() {
            Some(file) if file.exists() => std::fs::remove_file(file)
                .map_err(|e| format!("cannot remove {}: {e}", file.display())),
            _ => Ok(()),
        }
    }
}

/// `text` written to `file` so only this user can read it.
fn write_private(file: &Path, text: &str) -> Result<(), String> {
    use std::io::Write as _;
    if let Some(dir) = file.parent() {
        std::fs::create_dir_all(dir).map_err(|e| format!("cannot make {}: {e}", dir.display()))?;
    }
    let mut options = std::fs::OpenOptions::new();
    options.write(true).create(true).truncate(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    options
        .open(file)
        .and_then(|mut f| f.write_all(text.as_bytes()))
        .map_err(|e| format!("cannot save the key in {}: {e}", file.display()))
}

/// The pictures asked for of Google: today's, for the daily limit, and this month's, to
/// show. Kept in its own file, beside the options but not one of them.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Tally {
    /// The day `today` counts.
    #[serde(default)]
    pub day: Option<NaiveDate>,
    #[serde(default)]
    pub today: u32,
    /// The first day of the month `this_month` counts.
    #[serde(default)]
    pub month: Option<NaiveDate>,
    #[serde(default)]
    pub this_month: u32,
}

/// The file the tally is kept in, in PowerWhittle's settings folder.
pub fn tally_file() -> Option<PathBuf> {
    crate::files::config_dir().map(|d| d.join("ai-pictures.json"))
}

fn first_of_month(day: NaiveDate) -> NaiveDate {
    day.with_day(1).unwrap_or(day)
}

impl Tally {
    /// The tally kept in `file`; none counted when there is none.
    pub fn load(file: &Path) -> Self {
        std::fs::read_to_string(file)
            .ok()
            .and_then(|text| serde_json::from_str(&text).ok())
            .unwrap_or_default()
    }

    /// Keeps the tally in `file`.
    pub fn save(&self, file: &Path) -> Result<(), String> {
        let text = serde_json::to_string_pretty(self).map_err(|e| e.to_string())?;
        if let Some(dir) = file.parent() {
            std::fs::create_dir_all(dir)
                .map_err(|e| format!("cannot make {}: {e}", dir.display()))?;
        }
        std::fs::write(file, text)
            .map_err(|e| format!("cannot keep the picture count in {}: {e}", file.display()))
    }

    /// Pictures asked for on `day`.
    pub fn on(&self, day: NaiveDate) -> u32 {
        if self.day == Some(day) { self.today } else { 0 }
    }

    /// Pictures asked for in the month `day` is in.
    pub fn in_month_of(&self, day: NaiveDate) -> u32 {
        if self.month == Some(first_of_month(day)) {
            self.this_month
        } else {
            0
        }
    }

    /// `made` more pictures asked for on `day`.
    pub fn add(&mut self, made: u32, day: NaiveDate) {
        self.today = self.on(day).saturating_add(made);
        self.this_month = self.in_month_of(day).saturating_add(made);
        self.day = Some(day);
        self.month = Some(first_of_month(day));
    }

    /// How many more may be asked for on `day` under a daily `limit`; `None` for no limit
    /// (a limit of 0).
    pub fn left(&self, limit: u32, day: NaiveDate) -> Option<u32> {
        (limit > 0).then(|| limit.saturating_sub(self.on(day)))
    }
}

/// Today, on this computer's clock.
pub fn today() -> NaiveDate {
    chrono::Local::now().date_naive()
}

/// Asks Google whether it takes `key`, without drawing anything (nothing is billed): `Ok`, or
/// why not, worded for the person. Waits for the answer, so run it off the window's thread.
pub fn check_key(key: &str) -> Result<(), String> {
    let answer = ureq::get("https://generativelanguage.googleapis.com/v1beta/models?pageSize=1")
        .header("x-goog-api-key", key.trim())
        .config()
        .http_status_as_error(false)
        .build()
        .call()
        .map_err(|e| format!("Google could not be reached ({e}). Check this computer is online"))?;
    match answer.status().as_u16() {
        200 => Ok(()),
        400 | 401 | 403 => Err(
            "Google turned this key down. Copy it again from Google AI Studio, with nothing \
             before or after it"
                .into(),
        ),
        429 => Err("Google is busy or the key's limit is reached; try again in a minute".into()),
        code => Err(format!(
            "Google answered with an error ({code}); try again later"
        )),
    }
}

/// Hands the key, as kept in `keys`, to every module that uses it.
pub fn share_key(keys: Option<&KeyStore>) {
    let key = keys.and_then(KeyStore::load);
    let shared = powerwhittle_modules::ai::shared();
    if let Ok(mut state) = shared.write() {
        state.key = key;
    }
}

/// Today's allowance under `limit`, handed to every module that uses the key, after what
/// they made since last time is added to `tally`. Whether the tally changed (to be kept).
pub fn share_allowance(tally: &mut Tally, limit: u32, day: NaiveDate) -> bool {
    let shared = powerwhittle_modules::ai::shared();
    let Ok(mut state) = shared.write() else {
        return false;
    };
    let made = state.take_made();
    if made > 0 {
        tally.add(made, day);
    }
    state.pictures_left = tally.left(limit, day);
    made > 0
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("pw-google-ai-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn day(d: &str) -> NaiveDate {
        d.parse().unwrap()
    }

    #[test]
    fn a_key_kept_in_a_file_is_private_and_can_be_forgotten() {
        let dir = temp("key");
        let store = KeyStore::File(dir.join("google-key"));
        assert_eq!(store.load(), None);
        assert_eq!(store.save("  my-key \n"), Ok(Kept::PrivateFile));
        assert_eq!(store.load().as_deref(), Some("my-key"));
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mode = std::fs::metadata(dir.join("google-key"))
                .unwrap()
                .permissions()
                .mode();
            assert_eq!(mode & 0o077, 0, "only its owner may read it");
        }
        store.forget().unwrap();
        assert_eq!(store.load(), None);
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn the_tally_counts_today_against_the_limit_and_starts_again_each_day_and_month() {
        let mut tally = Tally::default();
        assert_eq!(tally.left(25, day("2026-12-05")), Some(25));
        tally.add(2, day("2026-12-05"));
        tally.add(20, day("2026-12-05"));
        assert_eq!(tally.left(25, day("2026-12-05")), Some(3));
        tally.add(9, day("2026-12-05"));
        assert_eq!(
            tally.left(25, day("2026-12-05")),
            Some(0),
            "never below none"
        );
        assert_eq!(tally.left(0, day("2026-12-05")), None, "0 is no limit");
        // a new day: a fresh allowance, the month's count carried on
        assert_eq!(tally.left(25, day("2026-12-06")), Some(25));
        tally.add(1, day("2026-12-06"));
        assert_eq!(tally.in_month_of(day("2026-12-06")), 32);
        assert_eq!(tally.on(day("2026-12-06")), 1);
        // a new month
        assert_eq!(tally.in_month_of(day("2027-01-01")), 0);
        tally.add(4, day("2027-01-01"));
        assert_eq!(
            (
                tally.on(day("2027-01-01")),
                tally.in_month_of(day("2027-01-02"))
            ),
            (4, 4)
        );
    }

    #[test]
    fn the_tally_is_kept_in_its_own_file() {
        let dir = temp("tally");
        let file = dir.join("ai-pictures.json");
        assert_eq!(Tally::load(&file), Tally::default(), "none kept yet");
        let mut tally = Tally::default();
        tally.add(3, day("2026-12-05"));
        tally.save(&file).unwrap();
        assert_eq!(Tally::load(&file), tally);
        std::fs::write(&file, "not json").unwrap();
        assert_eq!(
            Tally::load(&file),
            Tally::default(),
            "a damaged file counts none"
        );
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn what_modules_made_joins_the_tally_and_their_allowance_follows_it() {
        let mut tally = Tally::default();
        let today = day("2026-12-05");
        assert!(!share_allowance(&mut tally, 5, today));
        assert_eq!(
            powerwhittle_modules::ai::shared()
                .read()
                .unwrap()
                .pictures_left,
            Some(5)
        );
        powerwhittle_modules::ai::shared().write().unwrap().made(2);
        assert!(share_allowance(&mut tally, 5, today), "kept");
        assert_eq!(tally.on(today), 2);
        assert_eq!(
            powerwhittle_modules::ai::shared()
                .read()
                .unwrap()
                .pictures_left,
            Some(3)
        );
        share_allowance(&mut tally, 0, today);
        assert_eq!(
            powerwhittle_modules::ai::shared()
                .read()
                .unwrap()
                .pictures_left,
            None
        );
    }

    #[test]
    fn the_kept_key_is_shared_with_modules_and_forgetting_it_takes_it_back() {
        let dir = temp("share");
        let store = KeyStore::File(dir.join("google-key"));
        store.save("abc").unwrap();
        share_key(Some(&store));
        assert_eq!(
            powerwhittle_modules::ai::shared()
                .read()
                .unwrap()
                .key
                .as_deref(),
            Some("abc")
        );
        store.forget().unwrap();
        share_key(Some(&store));
        assert_eq!(powerwhittle_modules::ai::shared().read().unwrap().key, None);
        std::fs::remove_dir_all(dir).unwrap();
    }
}
