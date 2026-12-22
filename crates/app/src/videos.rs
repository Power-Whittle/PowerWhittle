//! Help videos: which help pages and Did You Know? tips have a video, read from `videos.json`
//! at the top of the repository. A ▶ shows at a place only when the file lists it, marks it
//! available and gives a video id that could be YouTube's; a place it does not list has none.
//!
//! ```json
//! {
//!   "version": 1,
//!   "base": "https://www.youtube.com/watch?v=",
//!   "updated": "2026-12-22",
//!   "videos": {
//!     "tip:hover_note": { "available": true, "video": "ecUECPzlHjQ", "minutes": 1 },
//!     "help:finding_help": { "available": false, "video": "ecUECPzlHjQ", "start": 30 }
//!   }
//! }
//! ```
//!
//! A place is `help:` and a help page's topic, or `tip:` and a tip's id. The link is `base`
//! and the video id, with `&t=30s` when `start` is set (whole seconds). Shorts use the same
//! `watch?v=` link, so they play in the ordinary player. `minutes` is how long the video
//! runs, shown on the tip's Watch button. `updated` is the day the file was last changed: with
//! looking for new videos turned off, a saved copy older than the one built in is set aside.
//!
//! The release carries the file it was built with ([`BUNDLED`]); the app also fetches the one
//! on GitHub as it starts and keeps the last good copy (`app::videos`).

use chrono::NaiveDate;
use serde::Deserialize;
use std::collections::BTreeMap;
use std::fmt::Write as _;

/// The `videos.json` this version was built with.
pub const BUNDLED: &str = include_str!("../../../videos.json");

/// The only version of the file this program reads.
const VERSION: u32 = 1;

/// Every video link starts with this: a file that points anywhere else is not read, so a
/// mistake (or a file served from elsewhere) can never send someone to another site.
pub const YOUTUBE: &str = "https://www.youtube.com/";

/// The kinds of place a video can belong to.
pub const KINDS: [&str; 2] = ["help", "tip"];

/// A video for one place: its link, and how long it runs when the file says.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Video {
    pub link: String,
    pub minutes: Option<u32>,
}

/// One place's line in the file.
#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
struct Entry {
    #[serde(default)]
    available: bool,
    video: String,
    #[serde(default)]
    start: Option<u32>,
    #[serde(default)]
    minutes: Option<u32>,
}

/// The whole file, as written. A field this program does not know is passed over, so a list
/// written for a newer version still reads in an older one ([`unknown_fields`] names them,
/// for the repository's own check).
#[derive(Deserialize)]
struct File {
    version: u32,
    base: String,
    #[serde(default)]
    updated: Option<NaiveDate>,
    #[serde(default)]
    videos: BTreeMap<String, serde_json::Value>,
}

/// The fields this version knows: the file's, and each place's line's.
#[cfg(test)]
const FILE_FIELDS: [&str; 4] = ["version", "base", "updated", "videos"];
#[cfg(test)]
const ENTRY_FIELDS: [&str; 4] = ["available", "video", "start", "minutes"];

/// The fields in a `videos.json` this version does not know, such as a misspelt
/// `avaliable`: the repository's file must have none, though the app passes them over.
#[cfg(test)]
pub fn unknown_fields(text: &str) -> Vec<String> {
    let Ok(serde_json::Value::Object(file)) = serde_json::from_str(text) else {
        return vec![];
    };
    let mut unknown: Vec<String> = file
        .keys()
        .filter(|k| !FILE_FIELDS.contains(&k.as_str()))
        .cloned()
        .collect();
    if let Some(serde_json::Value::Object(videos)) = file.get("videos") {
        for (place, entry) in videos {
            if let serde_json::Value::Object(entry) = entry {
                let odd = entry.keys().filter(|k| !ENTRY_FIELDS.contains(&k.as_str()));
                unknown.extend(odd.map(|k| format!("{place}: {k}")));
            }
        }
    }
    unknown
}

/// The videos a `videos.json` lists, by place.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Videos {
    base: String,
    /// The day the file was last changed, if it says.
    pub updated: Option<NaiveDate>,
    entries: BTreeMap<String, Entry>,
}

/// Whether `id` could be a YouTube video id: eleven letters, digits, `-` or `_`. Anything else
/// (a space, `&`, `#`, a whole link pasted in) is refused, so nothing can be slipped into the
/// link after it.
pub fn is_video_id(id: &str) -> bool {
    id.len() == 11
        && id
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
}

/// Whether `place` is written as a place can be: a kind, `:`, then a name of lower-case
/// letters, digits, `_` and `-`.
pub fn is_place(place: &str) -> bool {
    place.split_once(':').is_some_and(|(kind, name)| {
        KINDS.contains(&kind)
            && !name.is_empty()
            && name
                .bytes()
                .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_' || b == b'-')
    })
}

/// Reads a `videos.json`: the videos, and what was wrong with each line left out. The whole
/// file is refused (`Err`) when it will not read as JSON, is a version this program does not
/// know, or its links would not go to YouTube.
pub fn parse(text: &str) -> Result<(Videos, Vec<String>), String> {
    let file: File = serde_json::from_str(text).map_err(|e| format!("does not read: {e}"))?;
    if file.version != VERSION {
        return Err(format!(
            "is version {}; this program reads version {VERSION}",
            file.version
        ));
    }
    if !file.base.starts_with(YOUTUBE) {
        return Err(format!("base {:?} does not start {YOUTUBE}", file.base));
    }
    let mut problems = vec![];
    let mut entries = BTreeMap::new();
    for (place, line) in file.videos {
        let entry: Entry = match serde_json::from_value(line) {
            Ok(entry) => entry,
            Err(e) => {
                problems.push(format!("{place}: does not read: {e}"));
                continue;
            }
        };
        if !is_place(&place) {
            problems.push(format!("{place:?} is not a place (help:page or tip:id)"));
        } else if !is_video_id(&entry.video) {
            let id = &entry.video;
            problems.push(format!("{place}: {id:?} is not a YouTube video id"));
        } else {
            entries.insert(place, entry);
        }
    }
    let videos = Videos {
        base: file.base,
        updated: file.updated,
        entries,
    };
    Ok((videos, problems))
}

/// The videos built into this version.
pub fn bundled() -> Videos {
    parse(BUNDLED).map_or_else(|_| Videos::default(), |(v, _)| v)
}

/// Which list to use with only the one built in and a saved copy to go on: the saved copy,
/// unless the one built in was changed later.
pub fn newer(bundled: Videos, saved: Option<Videos>) -> Videos {
    match saved {
        Some(saved) if saved.updated >= bundled.updated => saved,
        _ => bundled,
    }
}

impl Videos {
    /// The video for `place` (`help:topic`, `tip:id`), when it has one that is available.
    pub fn video(&self, place: &str) -> Option<Video> {
        let entry = self.entries.get(place).filter(|e| e.available)?;
        let mut link = format!("{}{}", self.base, entry.video);
        if let Some(start) = entry.start.filter(|s| *s > 0) {
            let _ = write!(link, "&t={start}s");
        }
        Some(Video {
            link,
            minutes: entry.minutes,
        })
    }

    /// Every place the file names, available or not.
    pub fn places(&self) -> impl Iterator<Item = &str> {
        self.entries.keys().map(String::as_str)
    }

    /// The places the file names that are not in `known`.
    pub fn unknown<'a>(&'a self, known: &[String]) -> Vec<&'a str> {
        self.places()
            .filter(|p| !known.iter().any(|k| k == p))
            .collect()
    }

    /// How many places have a video available.
    pub fn available(&self) -> usize {
        self.entries.values().filter(|e| e.available).count()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn file(videos: &str) -> String {
        format!(
            r#"{{"version": 1, "base": "https://www.youtube.com/watch?v=", "videos": {{{videos}}}}}"#
        )
    }

    #[test]
    fn an_available_video_is_the_base_and_its_id() {
        let (v, problems) = parse(&file(
            r#""tip:hover_note": {"available": true, "video": "ecUECPzlHjQ", "minutes": 1}"#,
        ))
        .unwrap();
        assert_eq!(problems, Vec::<String>::new());
        assert_eq!(
            v.video("tip:hover_note"),
            Some(Video {
                link: "https://www.youtube.com/watch?v=ecUECPzlHjQ".into(),
                minutes: Some(1)
            })
        );
    }

    #[test]
    fn a_start_adds_the_seconds_to_skip() {
        let (v, _) = parse(&file(
            r#""help:offset": {"available": true, "video": "ecUECPzlHjQ", "start": 90}"#,
        ))
        .unwrap();
        assert_eq!(
            v.video("help:offset").unwrap().link,
            "https://www.youtube.com/watch?v=ecUECPzlHjQ&t=90s"
        );
    }

    #[test]
    fn a_place_not_available_or_not_listed_has_no_video() {
        let (v, _) = parse(&file(
            r#""help:offset": {"available": false, "video": "ecUECPzlHjQ"},
               "help:pocket": {"video": "ecUECPzlHjQ"}"#,
        ))
        .unwrap();
        assert_eq!(v.video("help:offset"), None);
        assert_eq!(
            v.video("help:pocket"),
            None,
            "available is false unless set"
        );
        assert_eq!(v.video("help:profile"), None);
        assert_eq!(v.available(), 0);
    }

    #[test]
    fn video_ids_are_eleven_of_youtubes_letters() {
        assert!(is_video_id("ecUECPzlHjQ"));
        assert!(is_video_id("Nx00m_7iH8o"));
        assert!(is_video_id("b8-l3UV6eKE"));
        for bad in [
            "",
            "abc",
            "ecUECPzlHjQx",
            "ecUECPzlHj ",
            "ecUECPzl&t=",
            "ecUECPzlHj#",
            "ecUECPzlHjé",
            "https://you",
        ] {
            assert!(!is_video_id(bad), "{bad:?}");
        }
    }

    #[test]
    fn a_bad_line_is_left_out_and_said_while_the_rest_are_read() {
        let (v, problems) = parse(&file(
            r#""tip:hover_note": {"available": true, "video": "ecUECPzlHjQ"},
               "tip:f1_help": {"available": true, "video": "not an id"},
               "lesson:intro": {"available": true, "video": "ecUECPzlHjQ"},
               "Help:Offset": {"available": true, "video": "ecUECPzlHjQ"}"#,
        ))
        .unwrap();
        assert!(v.video("tip:hover_note").is_some());
        assert_eq!(v.places().count(), 1);
        assert_eq!(problems.len(), 3, "{problems:?}");
    }

    #[test]
    fn places_are_a_kind_and_a_plain_name() {
        assert!(is_place("help:finding_help"));
        assert!(is_place("tip:f1_help"));
        assert!(is_place("help:v-carve"));
        for bad in [
            "help:", "help", ":x", "tip:F1", "tip:a b", "lesson:x", "help:x:y",
        ] {
            assert!(!is_place(bad), "{bad:?}");
        }
    }

    #[test]
    fn a_file_that_will_not_read_or_points_elsewhere_is_refused_whole() {
        assert!(parse("").is_err());
        assert!(parse("{").is_err());
        assert!(parse(r#"{"version": 2, "base": "https://www.youtube.com/watch?v="}"#).is_err());
        assert!(parse(r#"{"version": 1, "base": "https://example.com/?v="}"#).is_err());
        assert!(parse(r#"{"version": 1, "base": "file:///etc/"}"#).is_err());
        assert!(parse(r#"{"version": 1, "base": "https://www.youtube.com/watch?v="}"#).is_ok());
    }

    #[test]
    fn fields_from_a_newer_version_are_passed_over_but_named_for_the_repository() {
        let text = file(
            r#""tip:hover_note": {"available": true, "video": "ecUECPzlHjQ", "chapters": [1]},
               "tip:undo": {"avaliable": true, "video": "A_k91HBRvn8"},
               "tip:f1_help": {"available": "yes", "video": "gzFG2vYmrKU"}"#,
        )
        .replace(r#""version": 1,"#, r#""version": 1, "language": "en","#);
        let (v, problems) = parse(&text).unwrap();
        assert!(
            v.video("tip:hover_note").is_some(),
            "read in an older version"
        );
        assert_eq!(v.video("tip:undo"), None, "misspelt: not available");
        assert_eq!(problems.len(), 1, "one line that won't read: {problems:?}");
        assert_eq!(
            unknown_fields(&text),
            [
                "language",
                "tip:hover_note: chapters",
                "tip:undo: avaliable"
            ]
        );
    }

    #[test]
    fn the_saved_copy_is_used_unless_the_built_in_one_is_newer() {
        let at = |day: Option<&str>| Videos {
            updated: day.map(|d| d.parse().unwrap()),
            ..Videos::default()
        };
        let (old, new) = (Some("2026-12-01"), Some("2026-12-22"));
        assert_eq!(newer(at(old), Some(at(new))).updated, at(new).updated);
        assert_eq!(newer(at(new), Some(at(old))).updated, at(new).updated);
        assert_eq!(
            newer(at(new), Some(at(new))),
            at(new),
            "the same day: saved"
        );
        assert_eq!(newer(at(new), None), at(new));
        assert_eq!(newer(at(None), Some(at(None))), at(None));
    }

    #[test]
    fn unknown_places_are_named() {
        let (v, _) = parse(&file(
            r#""tip:hover_note": {"available": true, "video": "ecUECPzlHjQ"},
               "tip:gone": {"available": true, "video": "ecUECPzlHjQ"}"#,
        ))
        .unwrap();
        assert_eq!(v.unknown(&["tip:hover_note".to_owned()]), ["tip:gone"]);
    }

    #[test]
    fn the_videos_file_in_the_repository_reads_cleanly() {
        let (v, problems) = parse(BUNDLED).expect("videos.json");
        assert!(problems.is_empty(), "videos.json: {problems:?}");
        assert!(v.updated.is_some(), "videos.json needs its updated date");
        assert_eq!(unknown_fields(BUNDLED), Vec::<String>::new(), "misspelt?");
    }
}
