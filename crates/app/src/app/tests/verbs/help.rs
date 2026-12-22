//! Help: its windows and pages, the search, the tips, and each tool's first step.

use super::super::*;

impl Harness {
    // ---- the Help windows ----

    /// The Help window open (About, Credits, a help page, ...), if one is.
    pub(in super::super) fn info(&self) -> Option<Info> {
        self.app.info
    }

    /// Opens the Help window `info`, as its Help menu item does.
    pub(in super::super) fn open_info(&mut self, info: Info) {
        self.app.info = Some(info);
    }

    /// Types `text` in the Credits window's search box.
    pub(in super::super) fn search_credits(&mut self, text: &str) {
        text.clone_into(&mut self.app.credits.search);
    }

    /// Puts `text` on the status bar, as the app's own messages do.
    pub(in super::super) fn given_status(&mut self, text: &str) {
        self.app.status.set_message(text);
    }

    // ---- the help pages ----

    /// The help page `topic` as the Help window shows it, in Markdown.
    pub(in super::super) fn help_markdown(&self, topic: &str) -> String {
        self.app.help_markdown(topic)
    }

    /// The help page F1 opens in the dialog window named `name`, if any.
    pub(in super::super) fn dialog_help_topic(&self, name: &str) -> Option<&'static str> {
        self.app.dialog_help_topic(egui::Id::unique(name))
    }

    /// Every help page there is.
    pub(in super::super) fn all_help_topics(&self) -> Vec<&'static str> {
        self.app.all_help_topics()
    }

    /// The help pages of the tools on the pages and menus.
    pub(in super::super) fn help_topics(&self) -> Vec<&'static str> {
        self.app.help_topics()
    }

    /// Where the help finds `id`'s icon, `edge` points square, if it has one.
    pub(in super::super) fn help_icon_uri(&self, id: &str, edge: u16) -> Option<String> {
        self.app.help_icon_uri(id, edge)
    }

    /// What the page `topic` lists beside it (Related pages, Other tools like this).
    pub(in super::super) fn help_sidebar(&self, topic: &str) -> powerwhittle_help::wiki::Sidebar {
        self.app.help_sidebar(topic, &self.app.help_page(topic))
    }

    /// The help search's results for `query`: (topic, title, the line that matched).
    pub(in super::super) fn help_search_results(
        &mut self,
        query: &str,
    ) -> Vec<(&'static str, String, String)> {
        self.app.help_search_results(query)
    }

    /// The pages the help search reads, once it has searched: (topic, title, words).
    pub(in super::super) fn help_searched_pages(&self) -> &[(&'static str, String, String)] {
        self.app.help.pages()
    }

    /// Types `text` in the Help window's search box.
    pub(in super::super) fn search_help(&mut self, text: &str) {
        text.clone_into(&mut self.app.help.search);
    }

    /// What the Help window's search box holds.
    pub(in super::super) fn help_search(&self) -> &str {
        &self.app.help.search
    }

    // ---- guidance ----

    /// What `id`'s tip box says to select first, if it needs a selection.
    pub(in super::super) fn first_step_of(&self, id: &str) -> Option<String> {
        self.app.first_step_of(id)
    }

    /// Every tool on the Design and Toolpaths pages.
    pub(in super::super) fn page_tools(&self) -> Vec<&'static str> {
        let toolbar = &self.app.toolbar;
        toolbar
            .all_design_groups()
            .iter()
            .chain(&toolbar.toolpath_groups)
            .flat_map(|g| g.tools.iter().copied())
            .collect()
    }

    // ---- Announcements ----

    /// Announcements on, today being `today` (`YYYY-MM-DD`), and GitHub's `announcements.md`
    /// answering with what `github` gives.
    pub(in super::super) fn given_announcements(
        &mut self,
        today: &str,
        github: fn() -> Result<String, String>,
    ) {
        self.app.options.updates.show_announcements = true;
        self.app.announcements.today =
            Some(chrono::NaiveDate::parse_from_str(today, "%Y-%m-%d").unwrap());
        self.app.announcements.fetch = github;
    }

    /// PowerWhittle starting: the tip or announcements it opens, then GitHub's answer.
    pub(in super::super) fn start_cut_craft(&mut self) {
        self.app.tip = None;
        self.app.announcements.open = None;
        self.app.tip_at_startup();
        let ctx = self.ctx.clone();
        self.app.fetch_announcements_at_startup(&ctx);
        self.until_github_answers();
    }

    /// Frames until the look on GitHub for announcements is over.
    pub(in super::super) fn until_github_answers(&mut self) {
        for _ in 0..200 {
            self.frame(vec![]);
            if !self.app.announcements.asking() {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        self.frame(vec![]);
        self.frame(vec![]);
    }

    /// Whether PowerWhittle is asking GitHub for announcements.
    pub(in super::super) fn asking_github(&self) -> bool {
        self.app.announcements.asking()
    }

    /// The titles the Announcements window shows, if it is open.
    pub(in super::super) fn announcements_shown(&self) -> Option<Vec<String>> {
        let open = self.app.announcements.open.as_ref()?;
        Some(open.iter().map(|n| n.title.clone()).collect())
    }

    // ---- Did You Know? ----

    /// The tip the Did You Know? window shows, if it is open.
    pub(in super::super) fn tip(&self) -> Option<usize> {
        self.app.tip
    }

    /// Opens Did You Know? on tip `n`.
    pub(in super::super) fn open_tips(&mut self, n: usize) {
        self.app.open_tips(n);
    }

    /// Closes Did You Know?, as its Close does.
    pub(in super::super) fn close_tips(&mut self) {
        self.app.tip = None;
    }

    /// PowerWhittle starting: the tip it shows then, unless turned off.
    pub(in super::super) fn tip_at_startup(&mut self) {
        self.app.tip_at_startup();
    }

    /// Opens first-time setup, as the first launch does.
    pub(in super::super) fn open_first_run(&mut self) {
        self.app.open_first_run();
    }

    /// The icon a tip about the tool `id` shows, if there is one.
    pub(in super::super) fn tip_icon(&self, id: &str) -> Option<&str> {
        self.app.tip_icon(id)
    }

    /// The picture Did You Know? shows above `tip`.
    pub(in super::super) fn tip_picture(&self, tip: &crate::app::tips::Tip) -> Option<&str> {
        self.app.tip_picture(tip)
    }

    // ---- help videos ----

    /// The help videos list is `json` (a `videos.json`), and the web browser opens whatever it
    /// is asked to, or nothing when `browser` is false.
    pub(in super::super) fn given_videos(&mut self, json: &str, browser: bool) {
        self.app.videos.list = crate::videos::parse(json).expect("a videos.json").0;
        self.app.videos.open = if browser { opened } else { no_browser };
        OPENED.lock().unwrap().clear();
    }

    /// GitHub's videos list arriving: whether it was taken.
    pub(in super::super) fn github_videos(&mut self, answer: Result<String, String>) -> bool {
        let known = self.app.video_places();
        self.app.videos.take(answer, &known)
    }

    /// The link to `place`'s video in the list in use, if it has one.
    pub(in super::super) fn video_link(&self, place: &str) -> Option<String> {
        self.app.video(place).map(|v| v.link)
    }

    /// The links the web browser was asked to open.
    #[expect(
        clippy::unused_self,
        reason = "read like the other verbs, h.opened_links()"
    )]
    pub(in super::super) fn opened_links(&self) -> Vec<String> {
        OPENED.lock().unwrap().clone()
    }

    /// The link the window says to copy, when the browser did not open.
    pub(in super::super) fn unopened_video(&self) -> Option<String> {
        self.app.videos.unopened.clone()
    }

    /// The window holding a video link the web browser could not open, on `link`.
    pub(in super::super) fn given_unopened_video(&mut self, link: &str) {
        self.app.videos.unopened = Some(link.to_owned());
    }

    /// PowerWhittle starting with its last good videos list kept at `saved`, GitHub answering
    /// with `github` (when looking for new videos is on): frames until it has.
    pub(in super::super) fn start_with_videos(
        &mut self,
        saved: &std::path::Path,
        github: fn() -> Result<String, String>,
    ) {
        self.app.videos.fetch = github;
        let ctx = self.ctx.clone();
        self.app.start_help_videos(&ctx, Some(saved.to_owned()));
        for _ in 0..200 {
            self.frame(vec![]);
            if !self.app.videos.asking() {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
    }

    /// Every place a video can belong to.
    pub(in super::super) fn video_places(&self) -> Vec<String> {
        self.app.video_places()
    }
}

/// What the stand-in web browser was asked to open.
static OPENED: std::sync::Mutex<Vec<String>> = std::sync::Mutex::new(Vec::new());

/// A web browser that opens anything.
#[expect(
    clippy::unnecessary_wraps,
    reason = "stands in for the opener, which can fail"
)]
fn opened(link: &str) -> Result<(), String> {
    OPENED.lock().unwrap().push(link.to_owned());
    Ok(())
}

/// No web browser on this computer.
fn no_browser(link: &str) -> Result<(), String> {
    OPENED.lock().unwrap().push(link.to_owned());
    Err("no browser found".to_owned())
}
