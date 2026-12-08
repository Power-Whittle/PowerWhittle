//! What makes the Options window easy to find one's way round: each page's picture (a
//! coloured tile with a symbol, the same in the list and over the page), the chapters the
//! pages are listed under, a line under each page's name saying what it is for and the help
//! page that tells more, and Find, which lists every setting whose name or explanation holds
//! the words typed, on any page.

use crate::form::{Field, Kind};
use eframe::egui;
use powerwhittle_i18n::tr;

/// A chapter of the list: pages that are about the same kind of thing, under one heading.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Chapter {
    Looks,
    Working,
    Files,
    Connections,
    Inside,
}

impl Chapter {
    pub(super) const ALL: [Self; 5] = [
        Self::Looks,
        Self::Working,
        Self::Files,
        Self::Connections,
        Self::Inside,
    ];

    pub(super) fn name(self) -> String {
        match self {
            Self::Looks => tr!("options-chapter-looks"),
            Self::Working => tr!("options-chapter-working"),
            Self::Files => tr!("options-chapter-files"),
            Self::Connections => tr!("options-chapter-connections"),
            Self::Inside => tr!("options-chapter-inside"),
        }
    }
}

/// One Options page as the list and its heading show it.
#[derive(Clone, Copy, Debug)]
pub(super) struct Guide {
    /// The page's key in the options (`view_3d`).
    pub key: &'static str,
    /// The symbol drawn on its tile: one the app's fonts all have (a test checks).
    pub symbol: &'static str,
    /// The tile's colour.
    pub tint: [u8; 3],
    pub chapter: Chapter,
    /// The help page that says more.
    pub help: &'static str,
}

const BLUE: [u8; 3] = [0x3b, 0x6f, 0xc4];
const MAGENTA: [u8; 3] = [0xb0, 0x18, 0x7e];
const GREEN: [u8; 3] = [0x2e, 0x8b, 0x57];
const ORANGE: [u8; 3] = [0xd0, 0x6a, 0x1c];
const TEAL: [u8; 3] = [0x13, 0x86, 0x8f];
const PURPLE: [u8; 3] = [0x6d, 0x4a, 0xb8];
const SLATE: [u8; 3] = [0x5b, 0x67, 0x78];
const RED: [u8; 3] = [0xc0, 0x39, 0x2b];

/// Every page, in the order listed: by chapter, the pages most often wanted first.
pub(super) const GUIDES: &[Guide] = &[
    // how it looks
    guide(
        "appearance",
        "🎨",
        MAGENTA,
        Chapter::Looks,
        "colors_on_screen",
    ),
    guide("view_3d", "🎲", BLUE, Chapter::Looks, "view_3d"),
    guide("language", "🌐", TEAL, Chapter::Looks, "language"),
    guide("icons", "🖼", PURPLE, Chapter::Looks, "icons"),
    // how it works
    guide("general", "⚙", SLATE, Chapter::Working, "settings"),
    guide(
        "job_defaults",
        "📐",
        ORANGE,
        Chapter::Working,
        "getting_started",
    ),
    guide("toolpaths", "〰", GREEN, Chapter::Working, "toolpaths"),
    guide(
        "controls",
        "⌨",
        BLUE,
        Chapter::Working,
        "keyboard_shortcuts",
    ),
    guide("space_mouse", "🕹", PURPLE, Chapter::Working, "view_3d"),
    guide(
        "confirmations",
        "✔",
        GREEN,
        Chapter::Working,
        "confirmation_choices",
    ),
    // files, the Library and add-ons
    guide("import", "🗁", ORANGE, Chapter::Files, "saving_jobs"),
    guide("library", "📚", TEAL, Chapter::Files, "settings"),
    guide("backups", "💾", BLUE, Chapter::Files, "backups"),
    guide("modules", "🔌", PURPLE, Chapter::Files, "settings"),
    // what goes out to the internet, and what comes in
    guide("updates", "🔃", GREEN, Chapter::Connections, "updates"),
    guide(
        "bug_reports",
        "🐛",
        RED,
        Chapter::Connections,
        "bug_reports",
    ),
    guide(
        "google_ai",
        "✨",
        MAGENTA,
        Chapter::Connections,
        "google_ai",
    ),
    guide("web_api", "⇄", TEAL, Chapter::Connections, "web_api"),
    // under the hood
    guide("performance", "⚡", ORANGE, Chapter::Inside, "settings"),
    guide("advanced", "🔧", RED, Chapter::Inside, "settings"),
];

const fn guide(
    key: &'static str,
    symbol: &'static str,
    tint: [u8; 3],
    chapter: Chapter,
    help: &'static str,
) -> Guide {
    Guide {
        key,
        symbol,
        tint,
        chapter,
        help,
    }
}

/// The page keyed `key`; a page added without one is drawn plainly (a test asks for one).
pub(super) fn of(key: &str) -> Option<&'static Guide> {
    GUIDES.iter().find(|g| g.key == key)
}

/// A page's key as its words are found in Fluent: `options-page-view-3d`.
fn about_key(key: &str) -> String {
    format!("options-page-{}", key.replace('_', "-"))
}

/// What a page is for, in a line.
pub(super) fn about(key: &str) -> String {
    powerwhittle_i18n::tr(&about_key(key))
}

/// The pages' places in `fields` in the order the list shows them, under their chapters: a
/// page with no guide goes last, under no heading.
pub(super) fn listed(fields: &[Field]) -> Vec<(Option<Chapter>, Vec<usize>)> {
    let mut out: Vec<(Option<Chapter>, Vec<usize>)> = Chapter::ALL
        .iter()
        .map(|&c| {
            let pages = GUIDES
                .iter()
                .filter(|g| g.chapter == c)
                .filter_map(|g| fields.iter().position(|f| f.key == g.key))
                .collect();
            (Some(c), pages)
        })
        .collect();
    let others: Vec<usize> = (0..fields.len())
        .filter(|&i| of(&fields[i].key).is_none())
        .collect();
    out.push((None, others));
    out.retain(|(_, pages)| !pages.is_empty());
    out
}

/// The tile of page `key`, `edge` points square: its colour with its symbol in white.
pub(super) fn tile(ui: &mut egui::Ui, key: &str, edge: f32) -> egui::Response {
    let (rect, response) = ui.allocate_exact_size(egui::vec2(edge, edge), egui::Sense::hover());
    let Some(g) = of(key) else {
        return response;
    };
    let [r, gr, b] = g.tint;
    let painter = ui.painter_at(rect);
    painter.rect_filled(rect, edge * 0.24, egui::Color32::from_rgb(r, gr, b));
    painter.text(
        rect.center(),
        egui::Align2::CENTER_CENTER,
        g.symbol,
        egui::FontId::proportional(edge * 0.62),
        egui::Color32::WHITE,
    );
    response
}

/// A row of the list: the page's tile and name, picked or not. A `badge` (how many of its
/// settings are new) shows as a small count after the name.
pub(super) fn list_row(
    ui: &mut egui::Ui,
    key: &str,
    name: &str,
    picked: bool,
    badge: usize,
) -> egui::Response {
    let row = ui.spacing().interact_size.y;
    let width = ui.available_width();
    let (rect, response) =
        ui.allocate_exact_size(egui::vec2(width, row * 1.12), egui::Sense::click());
    let visuals = ui.style().interact_selectable(&response, picked);
    if picked {
        // the page open: a birch board with a walnut edge, the welcome's woods
        ui.painter()
            .rect_filled(rect, 6.0, super::chrome::BIRCH.gamma_multiply(0.38));
        let edge = egui::Rect::from_min_size(rect.min, egui::vec2(3.0, rect.height()))
            .shrink2(egui::vec2(0.0, 4.0));
        ui.painter().rect_filled(edge, 1.5, super::chrome::WALNUT);
    } else if response.hovered() {
        ui.painter()
            .rect_filled(rect, 6.0, visuals.weak_bg_fill.gamma_multiply(0.9));
    }
    let mut inner = ui.new_child(
        egui::UiBuilder::new()
            .max_rect(rect.shrink2(egui::vec2(6.0, 2.0)))
            .layout(egui::Layout::left_to_right(egui::Align::Center)),
    );
    tile(&mut inner, key, row * 0.92);
    inner.add_space(4.0);
    let text = egui::RichText::new(name).color(visuals.text_color());
    inner.add(egui::Label::new(if picked { text.strong() } else { text }).selectable(false));
    if badge > 0 {
        new_badge(&mut inner, Some(badge));
    }
    response.widget_info(|| egui::WidgetInfo::selected(egui::Role::Tab, true, picked, name));
    response
}

/// The small "New" pill beside something added since this computer last had PowerWhittle;
/// with a count, how many.
pub(super) fn new_badge(ui: &mut egui::Ui, count: Option<usize>) {
    let words = match count {
        Some(n) if n > 1 => tr!("options-new-count", count = n),
        _ => tr!("options-new"),
    };
    let text = egui::RichText::new(words)
        .small()
        .strong()
        .color(egui::Color32::WHITE);
    egui::Frame::new()
        .fill(egui::Color32::from_rgb(MAGENTA[0], MAGENTA[1], MAGENTA[2]))
        .corner_radius(8.0)
        .inner_margin(egui::Margin::symmetric(6, 1))
        .show(ui, |ui| ui.label(text));
}

/// The top of a page: its tile, its name large, what it is for, and a link to the help page
/// that says more. Whether the link was clicked.
pub(super) fn heading(ui: &mut egui::Ui, key: &str, name: &str) -> bool {
    let mut more = false;
    ui.horizontal(|ui| {
        let edge = ui.spacing().interact_size.y * 1.8;
        tile(ui, key, edge);
        ui.add_space(6.0);
        ui.vertical(|ui| {
            ui.heading(name);
            // what it is for, then Tell me more on the same line when it fits
            ui.horizontal_wrapped(|ui| {
                let about = about(key);
                if !about.is_empty() && !about.starts_with("options-page-") {
                    ui.label(egui::RichText::new(about).weak());
                }
                if of(key).is_some() && ui.link(tr!("options-tell-me-more")).clicked() {
                    more = true;
                }
            });
        });
    });
    ui.separator();
    more
}

/// A setting Find turned up: its page (by its place in the list), its key on that page, and
/// how it reads in the results.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Found {
    pub page: usize,
    pub key: String,
    pub name: String,
    pub help: Option<String>,
}

/// Every setting on any page whose name, explanation or page name holds all of `words`
/// (case ignored), pages in the list's order. A page whose own name matches is listed as the
/// page itself, with an empty key.
pub(super) fn find(fields: &[Field], words: &str) -> Vec<Found> {
    let words: Vec<String> = words.split_whitespace().map(str::to_lowercase).collect();
    if words.is_empty() {
        return vec![];
    }
    let holds = |text: &str| {
        let text = text.to_lowercase();
        words.iter().all(|w| text.contains(w.as_str()))
    };
    let mut out = vec![];
    for (_, pages) in listed(fields) {
        for page in pages {
            let f = &fields[page];
            if holds(&f.label) {
                out.push(Found {
                    page,
                    key: String::new(),
                    name: f.label.clone(),
                    help: Some(about(&f.key)).filter(|a| !a.starts_with("options-page-")),
                });
            }
            let Kind::Group(inner) = &f.kind else {
                continue;
            };
            for s in inner {
                let all = format!("{} {}", s.label, s.help.as_deref().unwrap_or_default());
                if holds(&all) {
                    out.push(Found {
                        page,
                        key: s.key.clone(),
                        name: s.label.clone(),
                        help: s.help.clone(),
                    });
                }
            }
        }
    }
    out
}

/// A setting Find turned up, in the list: its page's tile, the page's name small over the
/// setting's, both wrapping in the narrow list rather than running off it. The setting's
/// name, which is the link.
pub(super) fn found_row(ui: &mut egui::Ui, fields: &[Field], hit: &Found) -> egui::Response {
    let page = &fields[hit.page];
    let row = ui.horizontal(|ui| {
        tile(ui, &page.key, ui.spacing().interact_size.y);
        ui.vertical(|ui| {
            if !hit.key.is_empty() {
                let place = egui::RichText::new(&page.label).small().weak();
                ui.add(egui::Label::new(place).wrap());
            }
            let name = egui::RichText::new(&hit.name).color(ui.visuals().hyperlink_color);
            ui.add(egui::Label::new(name).sense(egui::Sense::click()).wrap())
                .on_hover_cursor(egui::CursorIcon::PointingHand)
        })
        .inner
    });
    ui.add_space(2.0);
    match &hit.help {
        Some(help) => row.inner.on_hover_text(help),
        None => row.inner,
    }
}

/// A setting Find led to, ringed and scrolled into sight as a hint's setting is; a page
/// found by its own name rings nothing.
pub(super) fn ring(ctx: &egui::Context, hit: &Found) {
    if hit.key.is_empty() {
        crate::marks::clear_spotlight(ctx);
    } else {
        crate::marks::spotlight(ctx, &format!("field:{}", hit.key));
    }
}

/// The list down the left of Options: the pages under their chapters, each with how many of
/// its settings are `new`; or, while Find holds `words`, the settings they turn up. Picking
/// one opens its page (`page`), and a setting found is ringed there and Find emptied.
pub(super) fn page_list(
    ui: &mut egui::Ui,
    fields: &[Field],
    page: &mut usize,
    words: &mut String,
    new: &[(String, String)],
) {
    let typed = words.trim().to_owned();
    if !typed.is_empty() {
        let found = find(fields, &typed);
        if found.is_empty() {
            ui.weak(tr!("options-find-nothing"));
        }
        for hit in found {
            if found_row(ui, fields, &hit).clicked() {
                *page = hit.page;
                ring(ui.ctx(), &hit);
                words.clear();
            }
        }
        return;
    }
    for (chapter, pages) in listed(fields) {
        if let Some(chapter) = chapter {
            ui.add_space(6.0);
            let heading = egui::RichText::new(chapter.name().to_uppercase())
                .small()
                .weak();
            ui.label(heading);
        }
        for i in pages {
            let shown = &fields[i];
            let count = new.iter().filter(|(p, _)| *p == shown.key).count();
            if list_row(ui, &shown.key, &shown.label, i == *page, count).clicked() {
                *page = i;
                // a page picked from the list: no setting held in sight
                crate::marks::clear_spotlight(ui.ctx());
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pages() -> Vec<Field> {
        let schema = serde_json::to_value(schemars::schema_for!(crate::options::Options))
            .expect("a schema serialises");
        crate::form::fields(&schema)
    }

    #[test]
    fn every_options_page_has_a_tile_a_chapter_and_words_saying_what_it_is_for() {
        let english = powerwhittle_i18n::english();
        for f in pages() {
            assert!(of(&f.key).is_some(), "{}: give it a guide in GUIDES", f.key);
            let key = about_key(&f.key);
            assert!(
                english.words(&key, None).is_some(),
                "{key} is missing from locales/en/options.ftl"
            );
        }
    }

    #[test]
    fn every_guide_is_a_page_and_its_help_page_is_there() {
        let pages = pages();
        for g in GUIDES {
            assert!(
                pages.iter().any(|f| f.key == g.key),
                "{}: no such page",
                g.key
            );
            assert!(
                powerwhittle_help::page(g.help).is_some(),
                "{}: no help page {}",
                g.key,
                g.help
            );
        }
    }

    #[test]
    fn the_list_has_every_page_once_under_its_chapter() {
        let pages = pages();
        let listed = listed(&pages);
        let mut seen: Vec<usize> = listed.iter().flat_map(|(_, p)| p.clone()).collect();
        seen.sort_unstable();
        assert_eq!(seen, (0..pages.len()).collect::<Vec<_>>());
        assert_eq!(listed[0].0, Some(Chapter::Looks));
    }

    #[test]
    fn find_turns_up_a_setting_by_what_its_explanation_says_on_any_page() {
        let pages = pages();
        let found = find(&pages, "VIEW CUBE SIZE");
        assert!(found.iter().any(|f| f.key == "cube_size"), "{found:?}");
        assert_eq!(find(&pages, "   "), Vec::<Found>::new());
        assert_eq!(find(&pages, "nothing-has-these-words"), Vec::<Found>::new());
        let page = find(&pages, "backups");
        assert!(page.iter().any(|f| f.key.is_empty()), "the page itself");
    }
}
