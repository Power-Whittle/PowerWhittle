//! The ▶ Watch buttons: which help pages and tips have a video ([`crate::videos`]), the list
//! read from GitHub as PowerWhittle starts (Options ▸ Updates ▸ Look for new help videos), the
//! last good copy kept for next time, and opening a video in the web browser, with a window
//! holding the link to copy when no browser opens.

use super::{CutCraftApp, egui};
use crate::videos::{self, Video, Videos};
use powerwhittle_i18n::tr;
use std::path::PathBuf;
use std::sync::mpsc::{Receiver, channel};

/// The help videos list, and the fetch from GitHub.
pub(super) struct HelpVideos {
    /// The list in use: the one built in, the last good copy, or GitHub's.
    pub list: Videos,
    /// The fetch going on.
    rx: Option<Receiver<Result<String, String>>>,
    /// What asks GitHub (a stand-in in tests).
    pub fetch: fn() -> Result<String, String>,
    /// What opens a link in the web browser (a stand-in in tests).
    pub open: fn(&str) -> Result<(), String>,
    /// Where the last good copy from GitHub is kept; nowhere in tests.
    pub saved: Option<PathBuf>,
    /// A link the browser could not open, shown with Copy Link.
    pub unopened: Option<String>,
}

impl Default for HelpVideos {
    fn default() -> Self {
        Self {
            list: videos::bundled(),
            rx: None,
            fetch: powerwhittle_updater::videos,
            open: open_in_browser,
            saved: None,
            unopened: None,
        }
    }
}

/// Opens `link` in the computer's web browser. Some computers report success when no browser
/// came up, so the buttons also offer Copy Video Link on a right-click.
fn open_in_browser(link: &str) -> Result<(), String> {
    webbrowser::open(link).map_err(|e| e.to_string())
}

/// Where the last good `videos.json` from GitHub is kept.
fn saved_path() -> Option<PathBuf> {
    crate::files::config_dir().map(|d| d.join("videos.json"))
}

impl HelpVideos {
    /// Whether GitHub is being asked.
    pub fn asking(&self) -> bool {
        self.rx.is_some()
    }

    /// GitHub's answer, once it has come.
    fn answer(&mut self) -> Option<Result<String, String>> {
        let answer = self.rx.as_ref()?.try_recv().ok()?;
        self.rx = None;
        Some(answer)
    }

    /// Takes in GitHub's answer, keeping it (and a copy on disk) only when it reads: whether it
    /// was taken. Places it names that are not in `known` (this version's) are logged; they
    /// show nowhere.
    pub fn take(&mut self, answer: Result<String, String>, known: &[String]) -> bool {
        let text = match answer {
            Ok(text) => text,
            Err(e) => {
                log::info!("no help videos list from GitHub, keeping the one in use: {e}");
                return false;
            }
        };
        let (list, problems) = match videos::parse(&text) {
            Ok(read) => read,
            Err(e) => {
                log::warn!("videos.json from GitHub {e}; keeping the one in use");
                return false;
            }
        };
        for p in problems {
            log::warn!("videos.json: {p}");
        }
        for place in list.unknown(known) {
            log::info!("videos.json: {place} is not in this version, left out");
        }
        if let Some(path) = &self.saved {
            match std::fs::write(path, &text) {
                Ok(()) => log::info!("saved the help videos list to {}", path.display()),
                Err(e) => log::warn!("could not save the help videos list: {e}"),
            }
        }
        log::info!("help videos from GitHub: {} available", list.available());
        self.list = list;
        true
    }
}

impl CutCraftApp {
    /// As PowerWhittle starts: the last good list kept on this computer (unless the one built
    /// in is newer), then, unless turned off, GitHub's in the background.
    pub(super) fn help_videos_at_startup(&mut self, ctx: &egui::Context) {
        self.start_help_videos(ctx, saved_path());
    }

    /// [`Self::help_videos_at_startup`], keeping the last good copy at `saved`.
    pub(super) fn start_help_videos(&mut self, ctx: &egui::Context, saved: Option<PathBuf>) {
        let v = &mut self.videos;
        v.saved = saved;
        let saved = v
            .saved
            .as_ref()
            .and_then(|p| std::fs::read_to_string(p).ok())
            .and_then(|text| match videos::parse(&text) {
                Ok((list, _)) => Some(list),
                Err(e) => {
                    log::warn!("the saved help videos list {e}; using the built-in one");
                    None
                }
            });
        v.list = videos::newer(videos::bundled(), saved);
        if self.options.updates.look_for_videos {
            self.fetch_help_videos(ctx);
        }
    }

    /// Asks GitHub for its videos list in the background, unless already asking.
    pub(super) fn fetch_help_videos(&mut self, ctx: &egui::Context) {
        if self.videos.rx.is_some() {
            return;
        }
        let (tx, rx) = channel();
        self.videos.rx = Some(rx);
        let (fetch, ctx) = (self.videos.fetch, ctx.clone());
        std::thread::spawn(move || {
            let _ = tx.send(fetch());
            ctx.request_repaint();
        });
    }

    /// Every place a video can belong to in this version: each help page (`help:`) and each
    /// of PowerWhittle's own tips (`tip:`). The list is also written to `videos-places.txt`.
    pub(super) fn video_places(&self) -> Vec<String> {
        let mut places: Vec<String> = self
            .all_help_topics()
            .into_iter()
            .map(|t| format!("help:{t}"))
            .collect();
        places.extend(
            super::tips::TIPS
                .iter()
                .filter_map(|t| t.id)
                .map(|id| format!("tip:{id}")),
        );
        places.sort();
        places.dedup();
        places
    }

    /// The video for `place`, when there is one.
    pub(super) fn video(&self, place: &str) -> Option<Video> {
        self.videos.list.video(place)
    }

    /// Opens `video` in the web browser; when that fails, the window with its link to copy.
    pub(super) fn watch(&mut self, video: &Video) {
        powerwhittle_bug_report::logs::step(&format!("Watch video {}", video.link));
        match (self.videos.open)(&video.link) {
            Ok(()) => log::info!("opened {} in the web browser", video.link),
            Err(e) => {
                log::error!("could not open the web browser for {}: {e}", video.link);
                self.videos.unopened = Some(video.link.clone());
            }
        }
    }

    /// Each frame: GitHub's answer, and the window holding a link the browser did not open.
    pub(super) fn help_videos_window(&mut self, ctx: &egui::Context) {
        if let Some(answer) = self.videos.answer() {
            let known = self.video_places();
            self.videos.take(answer, &known);
        }
        let Some(link) = self.videos.unopened.clone() else {
            return;
        };
        let mut open = true;
        let mut close = false;
        let size = egui::vec2(24.0, 7.0) * ctx.global_style().spacing.interact_size.y;
        let id = egui::Id::unique("video_link");
        let title = tr!("videos-no-browser-title");
        powerwhittle_bug_report::dialog(ctx, id, &title, size, &mut open, |ui| {
            ui.label(tr!("videos-no-browser"));
            ui.add_space(ui.spacing().item_spacing.y);
            let mut shown = link.as_str();
            ui.add(egui::TextEdit::singleline(&mut shown).desired_width(f32::INFINITY));
            ui.horizontal(|ui| {
                let copied = egui::Id::unique("video_link_copied");
                if ui.button(tr!("videos-copy")).clicked() {
                    ui.ctx().copy_text(link.clone());
                    ui.data_mut(|d| d.insert_temp(copied, true));
                }
                if ui.button(tr!("videos-close")).clicked() {
                    close = true;
                }
                if ui.data(|d| d.get_temp::<bool>(copied)).unwrap_or(false) {
                    ui.weak(tr!("videos-copied"));
                }
            });
        });
        if !open || close {
            self.videos.unopened = None;
            ctx.data_mut(|d| d.remove::<bool>(egui::Id::unique("video_link_copied")));
        }
    }
}

/// A ▶ button that opens `video`, with Copy Video Link on a right-click: whether it was
/// pressed.
pub(super) fn watch_button(ui: &mut egui::Ui, video: &Video, text: String, tip: String) -> bool {
    let button = ui.button(text).on_hover_text(tip);
    button.context_menu(|ui| {
        if ui.button(tr!("videos-copy-link")).clicked() {
            ui.ctx().copy_text(video.link.clone());
            ui.close();
        }
    });
    button.clicked()
}

/// The words on a tip's Watch button: how long the video runs, when the list says.
pub(super) fn tip_button_words(video: &Video) -> String {
    match video.minutes {
        Some(minutes) => tr!("videos-watch-minutes", minutes = minutes),
        None => tr!("videos-watch-tip"),
    }
}
