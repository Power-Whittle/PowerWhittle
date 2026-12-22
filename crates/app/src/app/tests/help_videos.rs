//! Help videos: the ▶ Watch buttons on tips and help pages, the page of tips, the list from
//! GitHub, and the window holding a link the web browser could not open.

use super::*;

/// A list with one tip and one help page that have a video, and a tip whose video is not out.
const LIST: &str = r#"{
  "version": 1,
  "base": "https://www.youtube.com/watch?v=",
  "videos": {
    "tip:hover_note": {"available": true, "video": "ecUECPzlHjQ", "minutes": 1},
    "tip:f1_help": {"available": false, "video": "gzFG2vYmrKU"},
    "help:finding_help": {"available": true, "video": "ONos5Y09qsk", "start": 30}
  }
}"#;

/// Where tip `id` is in the list of tips.
fn tip(id: &str) -> usize {
    super::tips::tips()
        .iter()
        .position(|t| t.id == Some(id))
        .unwrap()
}

#[test]
fn a_tip_with_a_video_has_a_watch_button_that_opens_it_in_the_browser() {
    let mut h = Harness::new();
    h.given_videos(LIST, true);
    h.open_tips(tip("f1_help"));
    h.frame(vec![]);
    h.frame(vec![]);
    assert!(h.text_at("Tell Me More…").is_some());
    assert!(
        h.text_at("▶ Watch (1 min)").is_none(),
        "its video is not out"
    );
    h.open_tips(tip("hover_note"));
    h.frame(vec![]);
    h.frame(vec![]);
    let watch = h.text_at("▶ Watch (1 min)").expect("a Watch button");
    h.click(watch, Modifiers::NONE);
    h.frame(vec![]);
    assert_eq!(
        h.opened_links(),
        ["https://www.youtube.com/watch?v=ecUECPzlHjQ"]
    );
    assert_eq!(h.tip(), Some(tip("hover_note")), "the tip stays open");
    assert_eq!(h.unopened_video(), None);
}

#[test]
fn with_no_browser_the_link_shows_with_copy_link() {
    let mut h = Harness::new();
    h.given_videos(LIST, false);
    h.open_tips(tip("hover_note"));
    h.frame(vec![]);
    h.frame(vec![]);
    let watch = h.text_at("▶ Watch (1 min)").unwrap();
    h.click(watch, Modifiers::NONE);
    h.frame(vec![]);
    h.frame(vec![]);
    let link = "https://www.youtube.com/watch?v=ecUECPzlHjQ";
    assert_eq!(h.unopened_video().as_deref(), Some(link));
    assert!(h.text_at(link).is_some(), "the link is shown");
    assert!(h.text_at("Copy Link").is_some());
    h.close_tips();
    h.frame(vec![]);
    let close = h.text_at("Close").unwrap();
    h.click(close, Modifiers::NONE);
    h.frame(vec![]);
    assert_eq!(h.unopened_video(), None);
}

#[test]
fn a_watch_button_copies_its_link_on_a_right_click() {
    let mut h = Harness::new();
    h.given_videos(LIST, true);
    h.open_tips(tip("hover_note"));
    h.frame(vec![]);
    h.frame(vec![]);
    let watch = h.text_at("▶ Watch (1 min)").unwrap();
    h.right_click(watch);
    assert!(h.text_at("Copy Video Link").is_some());
    assert!(h.opened_links().is_empty(), "a right-click opens nothing");
}

#[test]
fn a_help_page_with_a_video_has_watch_the_video_beside_its_title() {
    let mut h = Harness::new();
    h.given_videos(LIST, true);
    h.open_info(Info::Help("offset"));
    h.frame(vec![]);
    h.frame(vec![]);
    assert!(h.text_at("▶ Watch the video").is_none());
    h.open_info(Info::Help("finding_help"));
    h.frame(vec![]);
    h.frame(vec![]);
    let watch = h.text_at("▶ Watch the video").expect("a Watch button");
    h.click(watch, Modifiers::NONE);
    h.frame(vec![]);
    assert_eq!(
        h.opened_links(),
        ["https://www.youtube.com/watch?v=ONos5Y09qsk&t=30s"],
        "from where the list says to start"
    );
}

#[test]
fn the_page_of_tips_marks_each_tip_with_a_video() {
    let (list, _) = crate::videos::parse(LIST).unwrap();
    let page = super::tips::markdown(Some(&list));
    assert!(page.contains("(watch:tip:hover_note)"));
    assert!(!page.contains("watch:tip:f1_help"), "its video is not out");
    assert_eq!(page.matches("watch:tip:").count(), 1);
    assert!(
        !super::tips::markdown(None).contains("watch:"),
        "search reads the page without them"
    );
}

#[test]
fn githubs_list_is_used_once_it_reads_and_a_bad_one_changes_nothing() {
    let mut h = Harness::new();
    h.given_videos(LIST, true);
    assert!(!h.github_videos(Err("offline".into())));
    assert!(!h.github_videos(Ok("<html>not found</html>".into())));
    assert!(!h.github_videos(Ok(r#"{"version": 9, "base": "x"}"#.into())));
    assert!(
        h.video_link("tip:hover_note").is_some(),
        "the list in use kept"
    );
    let newer = r#"{"version": 1, "base": "https://www.youtube.com/watch?v=", "videos": {
        "tip:f1_help": {"available": true, "video": "gzFG2vYmrKU"},
        "tip:not_in_this_version": {"available": true, "video": "gzFG2vYmrKU"}}}"#;
    assert!(h.github_videos(Ok(newer.into())));
    assert_eq!(h.video_link("tip:hover_note"), None);
    assert_eq!(
        h.video_link("tip:f1_help").as_deref(),
        Some("https://www.youtube.com/watch?v=gzFG2vYmrKU")
    );
}

/// The list of places, beside `videos.json`.
fn places_file() -> std::path::PathBuf {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../videos-places.txt")
}

#[test]
fn every_place_in_videos_json_is_in_this_version_and_the_list_of_places_is_current() {
    let h = Harness::new();
    let places = h.video_places();
    assert!(
        places.iter().all(|p| crate::videos::is_place(p)),
        "{places:?}"
    );
    assert!(places.iter().any(|p| p == "help:finding_help"));
    assert!(places.iter().any(|p| p == "tip:hover_note"));
    let (list, problems) = crate::videos::parse(crate::videos::BUNDLED).unwrap();
    assert!(problems.is_empty(), "videos.json: {problems:?}");
    let unknown = list.unknown(&places);
    assert!(
        unknown.is_empty(),
        "videos.json names places this version does not have (see videos-places.txt): \
         {unknown:?}"
    );
    let written = std::fs::read_to_string(places_file()).unwrap_or_default();
    assert!(
        written
            .lines()
            .filter(|l| !l.starts_with('#'))
            .eq(places.iter().map(String::as_str)),
        "videos-places.txt is out of date: run `cargo test -p powerwhittle --bin powerwhittle \
         write_video_places -- --ignored`"
    );
}

/// Writes `videos-places.txt`, every place a video can belong to (`cargo test -p powerwhittle
/// --bin powerwhittle write_video_places -- --ignored`), after a help page or tip is added.
#[test]
#[ignore = "writes a file; run by hand"]
fn write_video_places() {
    let h = Harness::new();
    let mut out = String::from(
        "# Every place in videos.json a video can belong to: help:<page> and tip:<tip id>.\n\
         # Written by the test write_video_places; read by the video uploader.\n",
    );
    for p in h.video_places() {
        out.push_str(&p);
        out.push('\n');
    }
    std::fs::write(places_file(), out).unwrap();
}

/// A folder of this test's own, empty.
fn scratch(name: &str) -> std::path::PathBuf {
    let dir = std::env::temp_dir().join(format!("pw-videos-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

/// GitHub's list: one tip's video.
#[expect(
    clippy::unnecessary_wraps,
    reason = "stands in for the fetch, which can fail"
)]
fn github_has_one() -> Result<String, String> {
    Ok(
        r#"{"version": 1, "base": "https://www.youtube.com/watch?v=", "updated": "2099-01-01",
         "videos": {"tip:f1_help": {"available": true, "video": "gzFG2vYmrKU"}}}"#
            .to_owned(),
    )
}

fn github_offline() -> Result<String, String> {
    Err("could not reach GitHub".to_owned())
}

#[expect(
    clippy::unnecessary_wraps,
    reason = "stands in for the fetch, which can fail"
)]
fn github_garbled() -> Result<String, String> {
    Ok("<html>rate limited</html>".to_owned())
}

#[test]
fn at_start_githubs_list_is_used_and_kept_for_next_time() {
    let dir = scratch("kept");
    let saved = dir.join("videos.json");
    let mut h = Harness::new();
    h.given_options(|o| o.updates.look_for_videos = true);
    h.start_with_videos(&saved, github_has_one);
    assert!(
        h.video_link("tip:f1_help").is_some(),
        "GitHub's list in use"
    );
    assert_eq!(
        std::fs::read_to_string(&saved).unwrap(),
        github_has_one().unwrap(),
        "kept as it came"
    );
    // the next start, offline: the copy kept
    let mut h = Harness::new();
    h.given_options(|o| o.updates.look_for_videos = true);
    h.start_with_videos(&saved, github_offline);
    assert!(h.video_link("tip:f1_help").is_some(), "the copy kept");
    // a list that won't read changes neither the list nor the copy
    h.start_with_videos(&saved, github_garbled);
    assert!(h.video_link("tip:f1_help").is_some());
    assert_eq!(
        std::fs::read_to_string(&saved).unwrap(),
        github_has_one().unwrap()
    );
}

#[test]
fn with_looking_for_new_videos_off_github_is_not_asked() {
    let dir = scratch("off");
    let saved = dir.join("videos.json");
    let mut h = Harness::new();
    h.given_options(|o| o.updates.look_for_videos = false);
    h.start_with_videos(&saved, github_has_one);
    assert_eq!(h.video_link("tip:f1_help"), None, "the built-in list only");
    assert!(!saved.exists(), "nothing asked, nothing kept");
    // a copy kept from before is still used
    std::fs::write(&saved, github_has_one().unwrap()).unwrap();
    h.start_with_videos(&saved, github_offline);
    assert!(h.video_link("tip:f1_help").is_some());
}

#[test]
fn a_kept_copy_older_than_the_built_in_list_is_set_aside() {
    let dir = scratch("older");
    let saved = dir.join("videos.json");
    std::fs::write(
        &saved,
        r#"{"version": 1, "base": "https://www.youtube.com/watch?v=", "updated": "2000-01-01",
           "videos": {"tip:f1_help": {"available": true, "video": "gzFG2vYmrKU"}}}"#,
    )
    .unwrap();
    let mut h = Harness::new();
    h.given_options(|o| o.updates.look_for_videos = false);
    h.start_with_videos(&saved, github_offline);
    assert_eq!(
        h.video_link("tip:f1_help"),
        None,
        "the built-in list is newer"
    );
}
