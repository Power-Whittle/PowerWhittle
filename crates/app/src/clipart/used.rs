//! Recently used: when each file was last brought into a job, kept on its record by its
//! contents (so it follows the file, and is shared like its tags), and a clock in the corner
//! of the tile of a file used within Options ▸ Advanced ▸ Library: clock on files used
//! within (90 days unless changed).

use super::{Clipart, index::Index, limits};
use eframe::egui;
use powerwhittle_bug_report::hint::HoverHint as _;
use powerwhittle_i18n::tr;
use std::path::Path;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

impl Index {
    /// When `file` was last brought into a job, in milliseconds since 1970; `None`: never,
    /// or not fingerprinted yet.
    pub fn used(&self, file: &Path) -> Option<u64> {
        let fingerprint = self.fingerprint_of(file)?;
        (self.saved.records.get(fingerprint))
            .map(|r| r.used)
            .filter(|&t| t > 0)
    }

    /// Notes `file` as brought into a job at `when` (milliseconds since 1970). A file not
    /// fingerprinted yet isn't noted: it hasn't a record to keep it on.
    pub fn note_used(&mut self, file: &Path, when: u64) -> bool {
        let Some(fingerprint) = self.fingerprint_of(file).cloned() else {
            return false;
        };
        let record = self.saved.records.entry(fingerprint).or_default();
        if record.used >= when {
            return false;
        }
        record.used = when;
        if record.path.as_os_str().is_empty() {
            record.path = super::network::kept(file);
        }
        true
    }
}

impl Clipart {
    /// `file` was brought into a job: noted now, and saved.
    pub fn note_used(&mut self, file: &Path) {
        if self.index.note_used(file, now())
            && let Err(e) = self.index.save()
        {
            self.trouble = Some(e);
        }
    }
}

/// Whether a file last used at `used` (milliseconds since 1970) was used within `within`
/// of `now`.
pub(super) fn recent(used: Option<u64>, now: u64, within: Duration) -> bool {
    let within = u64::try_from(within.as_millis()).unwrap_or(u64::MAX);
    used.is_some_and(|t| now.saturating_sub(t) <= within)
}

/// The clock in the top corner of `file`'s tile, beside the favourite star, when it was
/// used recently; resting the pointer on it says how long ago.
pub(super) fn clock(ui: &egui::Ui, clipart: &Clipart, file: &Path, tile: egui::Rect) {
    let used = clipart.index.used(file);
    let now = now();
    if !recent(used, now, limits::recent()) {
        return;
    }
    let size = ui.spacing().interact_size.y * 0.8;
    // the star's place is to its left
    let rect = egui::Rect::from_min_size(
        tile.left_top() + egui::vec2(4.0 + size, 2.0),
        egui::vec2(size, size),
    );
    let colour = ui.visuals().strong_text_color();
    let painter = ui.painter();
    let centre = rect.center();
    let radius = size * 0.4;
    painter.circle_filled(centre, radius + 1.0, ui.visuals().extreme_bg_color);
    painter.circle_stroke(centre, radius, egui::Stroke::new(1.5, colour));
    // the hands at ten past ten... near enough: up, and to the right
    let hand = egui::Stroke::new(1.5, colour);
    painter.line_segment([centre, centre + egui::vec2(0.0, -radius * 0.7)], hand);
    painter.line_segment([centre, centre + egui::vec2(radius * 0.55, 0.0)], hand);
    let days = now.saturating_sub(used.unwrap_or(now)) / (24 * 60 * 60 * 1000);
    let id = ui.make_persistent_id(("used", file));
    let _ = ui
        .interact(rect, id, egui::Sense::hover())
        .on_hover_hint(tr!("clipart-used-recently-hint", days = days));
}

/// Now, in milliseconds since 1970.
pub(super) fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| u64::try_from(d.as_millis()).unwrap_or(u64::MAX))
}

#[cfg(test)]
mod tests {
    use super::*;

    const DAY: u64 = 24 * 60 * 60 * 1000;

    #[test]
    fn recent_is_within_the_days_set_and_never_for_a_file_never_used() {
        let now = 1_000 * DAY;
        let ninety = Duration::from_hours(24 * 90);
        assert!(recent(Some(now - DAY), now, ninety));
        assert!(recent(Some(now - 90 * DAY), now, ninety));
        assert!(!recent(Some(now - 91 * DAY), now, ninety));
        assert!(!recent(None, now, ninety));
        // a shorter setting: last week's is no longer recent
        assert!(!recent(
            Some(now - 7 * DAY),
            now,
            Duration::from_hours(24 * 3)
        ));
    }
}
