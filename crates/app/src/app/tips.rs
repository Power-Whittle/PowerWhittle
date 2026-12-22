//! Did You Know?: short tips for someone new to CAD/CAM, one shown when PowerWhittle starts
//! (Edit ▸ Options ▸ General turns that off) and all of them from Help ▸ Did You Know? and
//! the Help window's own page of them. PowerWhittle's own (see `re/SPEC.md`, Did You Know?).

use super::{CutCraftApp, Info, SPLASH_LOGO, egui};
use crate::options::WindowLayout;
use powerwhittle_i18n::tr;
use std::fmt::Write as _;
mod list;
pub(super) use list::*;

/// What a tip is about: the Help window's page of tips lists them under these, in this order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Area {
    Start,
    Drawing,
    Modelling,
    Toolpaths,
    Cutting,
    Program,
    Safety,
}

impl Area {
    /// Every subject, in the order the page lists them.
    pub const ALL: [Self; 7] = [
        Self::Start,
        Self::Drawing,
        Self::Modelling,
        Self::Toolpaths,
        Self::Cutting,
        Self::Program,
        Self::Safety,
    ];

    /// The page's heading for this subject, in the language in use.
    pub fn heading(self) -> String {
        match self {
            Self::Start => t!("Getting started"),
            Self::Drawing => t!("Drawing and editing"),
            Self::Modelling => t!("3D models"),
            Self::Toolpaths => t!("Toolpaths"),
            Self::Cutting => t!("Preview, save and send"),
            Self::Program => t!("Settings, help and updates"),
            Self::Safety => t!("Cutting safely"),
        }
    }
}

/// The picture above a tip's words.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Picture {
    /// A scene drawn for this tip alone, in `assets/icons/tips`.
    Scene(&'static str),
    /// A tool's button icon (by the tool's id), or another of PowerWhittle's icons (by its path),
    /// so the tool can be found by it.
    Icon(&'static str),
}

/// A tip: its picture, what it says (Markdown, in English: `tips-list.ftl` holds it for
/// translating, under [`Tip::words_key`]), what it is about and the help page that says
/// more (Tell Me More…); how often it comes up at start beside the others (`weight`), and the
/// layout it offers to try, if any (not shown to someone already in that layout).
#[derive(Clone, Copy, Debug)]
pub(super) struct Tip {
    /// Its permanent name, kept when it is reworded: `videos.json` names its video by it
    /// (`tip:` and the id). Tips an add-on brings have none.
    pub id: Option<&'static str>,
    pub area: Area,
    pub picture: Picture,
    pub text: &'static str,
    pub topic: &'static str,
    pub weight: u32,
    pub tries: Option<WindowLayout>,
}

impl Tip {
    /// This tip, coming up `weight` times as often as a plain one at start.
    const fn weighted(self, weight: u32) -> Self {
        Self { weight, ..self }
    }

    /// This tip, with a button to try `layout`; not shown in that layout.
    const fn tries(self, layout: WindowLayout) -> Self {
        Self {
            tries: Some(layout),
            ..self
        }
    }

    /// What names this tip in the list of tips shown: its words, hashed the same on every
    /// computer and version, so a tip that is reworded counts as new.
    pub fn key(&self) -> u64 {
        // FNV-1a
        self.text.bytes().fold(0xcbf2_9ce4_8422_2325, |hash, byte| {
            (hash ^ u64::from(byte)).wrapping_mul(0x0100_0000_01b3)
        })
    }

    /// The key of this tip's words in `locales/en/tips-list.ftl`: `tip-`, its first words and
    /// a check of them all, so a reworded tip gets a new key and an old translation never
    /// shows for it.
    pub fn words_key(&self) -> String {
        powerwhittle_i18n::text_key("tip", self.text)
    }

    /// What this tip says (Markdown) in the language in use, in English when it has none.
    pub fn words(&self) -> String {
        powerwhittle_i18n::tr_or(&self.words_key(), self.text)
    }
}

/// Which of `weights` (`(tip, weight)`) a `roll` lands on, each as likely as its weight;
/// `None` when there are none.
pub(super) fn pick(weights: &[(usize, u32)], roll: u64) -> Option<usize> {
    let total: u64 = weights.iter().map(|&(_, w)| u64::from(w)).sum();
    if total == 0 {
        return None;
    }
    let mut at = roll % total;
    weights.iter().find_map(|&(tip, w)| {
        if at < u64::from(w) {
            Some(tip)
        } else {
            at -= u64::from(w);
            None
        }
    })
}

/// A roll for `pick`, different each start.
fn roll() -> u64 {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_nanos());
    // spread the low bits, which change fastest, across all of them
    #[expect(clippy::cast_possible_truncation)]
    let nanos = nanos as u64;
    nanos.wrapping_mul(0x9e37_79b9_7f4a_7c15).rotate_left(17)
}

/// A tip with a scene of its own.
const fn scene(
    id: &'static str,
    area: Area,
    picture: &'static str,
    text: &'static str,
    topic: &'static str,
) -> Tip {
    Tip {
        id: Some(id),
        area,
        picture: Picture::Scene(picture),
        text,
        topic,
        weight: 1,
        tries: None,
    }
}

/// A tip about one tool, showing its icon and opening its help.
const fn tool(tip: &'static str, area: Area, id: &'static str, text: &'static str) -> Tip {
    Tip {
        id: Some(tip),
        area,
        picture: Picture::Icon(id),
        text,
        topic: id,
        weight: 1,
        tries: None,
    }
}

/// A tip showing `icon` (a tool's id or an icon's path), opening help page `topic`.
const fn icon(
    id: &'static str,
    area: Area,
    icon: &'static str,
    text: &'static str,
    topic: &'static str,
) -> Tip {
    Tip {
        id: Some(id),
        area,
        picture: Picture::Icon(icon),
        text,
        topic,
        weight: 1,
        tries: None,
    }
}

/// Every tip: PowerWhittle's own, then those the installed modules bring.
pub(super) fn tips() -> Vec<Tip> {
    let brought = crate::modules::tips().into_iter().map(|tip| Tip {
        id: None,
        area: if tip.toolpaths {
            Area::Toolpaths
        } else {
            Area::Drawing
        },
        picture: match tip.picture {
            crate::modules::TipPicture::Scene(key) => Picture::Scene(key),
            crate::modules::TipPicture::Tool(id) => Picture::Icon(id),
        },
        text: tip.text,
        topic: tip.topic,
        weight: 1,
        tries: None,
    });
    TIPS.iter().copied().chain(brought).collect()
}

/// The tip after `n`, starting over after the last.
pub(super) fn next(n: usize) -> usize {
    (n + 1) % tips().len()
}

/// The tip before `n`, the last before the first.
pub(super) fn previous(n: usize) -> usize {
    (n + tips().len() - 1) % tips().len()
}

/// Whether `tip` is for someone in `layout`: one offering to try a layout is not for those
/// already in it.
pub(super) fn offered(tip: &Tip, layout: WindowLayout) -> bool {
    tip.tries != Some(layout)
}

/// The tip to show at start, for someone in `layout` who has seen the tips keyed in `seen`:
/// one not seen yet, picked by weight with `roll`. Once every tip has been seen, `seen`
/// is emptied and they all come round again.
pub(super) fn startup_tip(layout: WindowLayout, seen: &mut Vec<u64>, roll: u64) -> Option<usize> {
    let unseen = |seen: &[u64]| -> Vec<(usize, u32)> {
        tips()
            .iter()
            .enumerate()
            .filter(|(_, t)| offered(t, layout) && !seen.contains(&t.key()))
            .map(|(n, t)| (n, t.weight))
            .collect()
    };
    let mut weights = unseen(seen);
    if weights.is_empty() {
        seen.clear();
        weights = unseen(seen);
    }
    pick(&weights, roll)
}

/// The link a tip's ▶ Video in the page of tips goes to: not a web address, so the Help window
/// opens it itself (see `app::videos`).
pub(super) fn watch_link(id: &str) -> String {
    format!("watch:tip:{id}")
}

/// The Help window's page of every tip, by subject, each linked to its help page and, when
/// `videos` lists one for it, marked ▶ Video, a link to watch it.
pub(super) fn markdown(videos: Option<&crate::videos::Videos>) -> String {
    let mut md = format!(
        "# {}\n\n{}\n",
        tr!("tools-did-you-know"),
        t!(
            "Short tips for getting more out of PowerWhittle. One is shown each time PowerWhittle \
             starts, one you have not seen yet (a few come up more often than others), until you \
             have seen them all and they come round again; turn that off in the tip's window or in \
             **Edit ▸ Options ▸ General**. A tip counts as seen once it is on screen, from \
             **Next** or **Previous** too. Which you have seen is kept with your settings on this \
             computer and goes nowhere else. The tip's window stays in front of PowerWhittle until \
             you close it (see [Windows that open beside PowerWhittle](help:contents)). Each tip's \
             **Tell me more** opens the help page about it."
        )
    );
    if videos.is_some_and(|v| v.places().any(|p| p.starts_with("tip:"))) {
        let _ = write!(
            md,
            "\n{}\n",
            t!(
                "A tip marked **▶ Video** has a short video of its own: click it to watch it in \
                 your web browser (see [Watch a video](help:finding_help))."
            )
        );
    }
    let more = t!("Tell me more");
    for area in Area::ALL {
        let _ = write!(md, "\n## {}\n\n", area.heading());
        for tip in tips().iter().filter(|t| t.area == area) {
            let _ = write!(md, "- {} [{more}](help:{})", tip.words(), tip.topic);
            let watch = tip
                .id
                .filter(|id| videos.is_some_and(|v| v.video(&format!("tip:{id}")).is_some()));
            if let Some(id) = watch {
                let _ = write!(md, " [{}]({})", tr!("videos-tip-has-video"), watch_link(id));
            }
            md.push('\n');
        }
    }
    md
}

/// What the tips window was closed or moved on with.
enum Press {
    Previous,
    Next,
    More(&'static str),
    Watch(crate::videos::Video),
    Try(WindowLayout),
    Close,
}

impl CutCraftApp {
    /// The icon `id` stands for: a tool's button icon, else the icon at that path.
    pub(super) fn tip_icon(&self, id: &str) -> Option<&str> {
        self.icons
            .find(self.explicit_icon(id), id)
            .or_else(|| self.icons.find(id, ""))
    }

    /// The picture `tip` shows, if it is drawn.
    pub(super) fn tip_picture(&self, tip: &Tip) -> Option<&str> {
        match tip.picture {
            Picture::Scene(path) => self.icons.find(path, ""),
            Picture::Icon(id) => self.tip_icon(id),
        }
    }

    /// Help ▸ Did You Know?, or startup: the tips window on `n`.
    pub(super) fn open_tips(&mut self, n: usize) {
        self.tip = Some(n % tips().len());
    }

    /// At startup, unless turned off: the announcements due today, else a tip not seen yet,
    /// picked by weight.
    pub(super) fn tip_at_startup(&mut self) {
        if self.announcements_at_startup()
            || !self.options.general.show_tips_at_startup
            || self.first_run.is_some()
            || self.new_settings.is_some()
        {
            return;
        }
        self.open_unseen_tip();
    }

    /// Help ▸ Did You Know?, and startup: the tips window on a tip not seen yet, picked by
    /// weight.
    pub(super) fn open_unseen_tip(&mut self) {
        let layout = self.options.general.layout;
        if let Some(n) = startup_tip(layout, &mut self.options.seen_tips, roll()) {
            self.open_tips(n);
        }
    }

    /// Next or Previous from tip `n`: the next tip `step` gives that is for this layout.
    fn step_tips(&self, n: usize, step: fn(usize) -> usize) -> usize {
        let layout = self.options.general.layout;
        let mut at = step(n);
        while at != n && !offered(&tips()[at], layout) {
            at = step(at);
        }
        at
    }

    /// Tip `n` was shown: remembered, so startup shows another until all have been seen.
    fn tip_seen(&mut self, n: usize) {
        let key = tips()[n].key();
        if !self.options.seen_tips.contains(&key) {
            self.options.seen_tips.push(key);
            self.save_options();
        }
    }

    /// First-time setup, the layout question, the announcements, then the tip, while open, and
    /// a video link the web browser could not open.
    pub(super) fn welcome_windows(&mut self, ctx: &egui::Context) {
        self.first_run_window(ctx);
        self.layout_window(ctx);
        self.new_settings_window(ctx);
        self.announcements_window(ctx);
        self.tips_window(ctx);
        self.help_videos_window(ctx);
    }

    /// The tips window, while it is open.
    pub(super) fn tips_window(&mut self, ctx: &egui::Context) {
        let Some(n) = self.tip else { return };
        self.tip_seen(n);
        let mut open = true;
        let mut show = self.options.general.show_tips_at_startup;
        let mut press = None;
        let size = egui::vec2(28.0, 20.0) * ctx.global_style().spacing.interact_size.y;
        let tip = tips()[n];
        let key = self.tip_picture(&tip).map(str::to_owned);
        let scene = matches!(tip.picture, Picture::Scene(_));
        let words = tip.words();
        let video = tip.id.and_then(|id| self.video(&format!("tip:{id}")));
        let title = tr!("tools-did-you-know");
        let (cache, icons) = (&mut self.tips_cache, &self.icons);
        let id = egui::Id::unique("did_you_know");
        powerwhittle_bug_report::dialog_with_panels(ctx, id, &title, size, &mut open, |ui| {
            // the tick box and Close stay in sight below however long the tip is
            egui::Panel::bottom("tips_footer")
                .frame(super::chrome::nested())
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.checkbox(&mut show, tr!("tips-show-a-tip-when-cut"));
                        if ui.button(tr!("tips-close")).clicked() {
                            press = Some(Press::Close);
                        }
                    });
                });
            egui::CentralPanel::default().show(ui, |ui| {
                egui::ScrollArea::vertical()
                    .auto_shrink(false)
                    .show(ui, |ui| {
                        // the next tip fades in
                        super::chrome::fade_in(ui, egui::Id::unique("tip_fade"), n);
                        ui.weak(tr!("tips-tip-of", number = n + 1, count = tips().len()));
                        // the picture across the top, in a 2:1 space, then the words under it: a scene
                        // fills the space; an icon is shown no bigger than it is drawn, in its middle
                        let wide = ui
                            .available_width()
                            .min(22.0 * ui.spacing().interact_size.y);
                        let picture = match &key {
                            Some(key) => icons.image(key),
                            None => egui::Image::from_bytes("bytes://splash-logo.jpg", SPLASH_LOGO),
                        };
                        let high = if scene || key.is_none() {
                            wide / 2.0
                        } else {
                            (wide / 2.0).min(7.0 * ui.spacing().interact_size.y)
                        };
                        let gap = (wide / 2.0 - high) / 2.0;
                        ui.add_space(gap);
                        ui.vertical_centered(|ui| {
                            // a measurement picture's letters stay the size of the words under it
                            crate::lettered::show(
                                ui,
                                &picture,
                                egui::vec2(wide, high),
                                crate::lettered::Fit::Whole,
                            );
                        });
                        ui.add_space(gap);
                        ui.add_space(ui.spacing().item_spacing.y);
                        egui_commonmark::CommonMarkViewer::new().show(ui, cache, &words);
                        ui.add_space(ui.spacing().item_spacing.y);
                        ui.horizontal(|ui| {
                            if ui.button(tr!("tips-previous")).clicked() {
                                press = Some(Press::Previous);
                            }
                            if ui.button(tr!("tips-next")).clicked() {
                                press = Some(Press::Next);
                            }
                            if ui.button(tr!("tips-tell-me-more")).clicked() {
                                press = Some(Press::More(tip.topic));
                            }
                            if let Some(video) = &video {
                                let words = super::videos::tip_button_words(video);
                                let hint = tr!("videos-watch-tip.tooltip");
                                if super::videos::watch_button(ui, video, words, hint) {
                                    press = Some(Press::Watch(video.clone()));
                                }
                            }
                            if let Some(layout) = tip.tries {
                                let name = super::layout_choice::name(layout);
                                if ui.button(tr!("tips-try-layout", layout = name)).clicked() {
                                    press = Some(Press::Try(layout));
                                }
                            }
                        });
                    });
            });
        });
        if show != self.options.general.show_tips_at_startup {
            self.options.general.show_tips_at_startup = show;
            self.save_options();
        }
        self.tip = if open {
            self.tip_pressed(n, press)
        } else {
            None
        };
    }

    /// The tip shown after `press` on tip `n`: none when the window closed.
    fn tip_pressed(&mut self, n: usize, press: Option<Press>) -> Option<usize> {
        match press {
            Some(Press::Previous) => Some(self.step_tips(n, previous)),
            Some(Press::Next) => Some(self.step_tips(n, next)),
            Some(Press::Try(layout)) => {
                self.options.general.layout = layout;
                self.save_options();
                None
            }
            Some(Press::More(topic)) => {
                self.info = Some(Info::Help(topic));
                None
            }
            Some(Press::Watch(video)) => {
                // the tip stays open, to read again after watching
                self.watch(&video);
                Some(n)
            }
            Some(Press::Close) => None,
            None => Some(n),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_roll_lands_on_each_tip_as_often_as_its_weight() {
        let weights = [(7, 1), (8, 5), (9, 2)];
        let mut landed = [0; 3];
        for roll in 0..800 {
            let tip = pick(&weights, roll).unwrap();
            landed[tip - 7] += 1;
        }
        assert_eq!(landed, [100, 500, 200]);
        assert_eq!(pick(&[], 3), None);
    }

    #[test]
    fn a_tips_key_is_its_words() {
        let tip = scene("x", Area::Start, "tips/x.png", "Some words", "x");
        assert_eq!(tip.key(), tip.weighted(3).key());
        let reworded = scene("x", Area::Start, "tips/x.png", "Other words", "x");
        assert_ne!(tip.key(), reworded.key());
        // the same on every computer and version: FNV-1a of "a"
        assert_eq!(
            scene("a", Area::Start, "", "a", "").key(),
            0xaf63_dc4c_8601_ec8c
        );
    }

    #[test]
    fn every_tip_has_its_own_id_that_can_name_a_video() {
        let mut ids = std::collections::BTreeSet::new();
        for tip in TIPS.iter() {
            let id = tip.id.expect("every built-in tip has an id");
            assert!(
                crate::videos::is_place(&format!("tip:{id}")),
                "{id:?}: lower-case letters, digits and _ only"
            );
            assert!(ids.insert(id), "two tips are called {id:?}");
        }
    }

    #[test]
    fn startup_skips_seen_tips_and_starts_over_once_all_are() {
        let mut seen: Vec<u64> = tips().iter().skip(1).map(Tip::key).collect();
        for roll in 0..20 {
            assert_eq!(startup_tip(WindowLayout::Ribbon, &mut seen, roll), Some(0));
        }
        seen.push(tips()[0].key());
        assert!(startup_tip(WindowLayout::Ribbon, &mut seen, 1).is_some());
        assert!(seen.is_empty(), "all seen: round again");
    }

    #[test]
    fn every_tip_has_its_english_words() {
        let english = powerwhittle_i18n::english();
        let problems: Vec<String> = TIPS
            .iter()
            .filter_map(|tip| {
                let key = tip.words_key();
                match english.words(&key, None) {
                    Some(got) if got == tip.text => None,
                    Some(got) => {
                        let said = tip.text;
                        Some(format!("{key} = {got:?}, but the code says {said:?}"))
                    }
                    None => Some(format!("{key} is missing ({:?})", tip.text)),
                }
            })
            .collect();
        assert!(
            problems.is_empty(),
            "crates/i18n/locales/en/tips-list.ftl does not match the tips; run `cargo test -p \
             cut-craft --bin powerwhittle write_tip_words -- --ignored` to write it again:\n{}",
            problems.join("\n")
        );
        let keys: Vec<String> = TIPS.iter().map(Tip::words_key).collect();
        let stale: Vec<&String> = english
            .keys()
            .iter()
            .filter(|k| k.starts_with("tip-") && !keys.contains(k))
            .collect();
        assert!(stale.is_empty(), "no tip says these any more: {stale:?}");
    }

    /// Writes `locales/en/tips-list.ftl` from the tips (`cargo test -p powerwhittle --bin
    /// cut-craft write_tip_words -- --ignored`), after a tip is added or reworded.
    #[test]
    #[ignore = "writes a file; run by hand"]
    fn write_tip_words() {
        let mut out = String::from(
            "# Every Did You Know? tip (src/app/tips/list.rs), by subject, keyed by its English \
             words (`tip-`, its\n# first words and a check of the whole tip), so a reworded tip \
             gets a new key. Each is Markdown:\n# keep its **bold**, its links and its \
             menu ▸ paths.\n",
        );
        for area in Area::ALL {
            let _ = write!(out, "\n## {}\n", area.heading());
            for tip in TIPS.iter().filter(|t| t.area == area) {
                let _ = writeln!(
                    out,
                    "{} ={}",
                    tip.words_key(),
                    powerwhittle_i18n::ftl_value(tip.text)
                );
            }
        }
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../i18n/locales/en/tips-list.ftl");
        std::fs::write(path, out).unwrap();
    }
}
