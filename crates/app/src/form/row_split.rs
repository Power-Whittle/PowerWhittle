//! The split between a block's settings (Options ▸ Appearance ▸ Setting rows): a thin line
//! in the gap already between two settings, a faint band behind every other one, or both,
//! so a setting's stacked choices are not read as the next one's. Neither adds height.
//!
//! Every block of settings goes through [`Split`]: the forms' grid, and the windows that
//! draw their own rows (Cutting, Edit Tabs), so they all look alike.

use crate::options::SettingRows;
use eframe::egui;

/// Sets how settings are split, as Options ▸ Appearance ▸ Setting rows says: kept in egui's
/// memory, so every form, and every window a form opens, follows it.
pub fn set_rows(ctx: &egui::Context, rows: SettingRows) {
    ctx.data_mut(|d| d.insert_temp(rows_id(), rows));
}

/// How settings are split (see [`set_rows`]).
pub fn rows(ctx: &egui::Context) -> SettingRows {
    ctx.data(|d| d.get_temp(rows_id())).unwrap_or_default()
}

fn rows_id() -> egui::Id {
    egui::Id::unique("setting_rows")
}

/// Where the lines and bands of a block go, from the top of each setting (`tops`, in order),
/// the block's bottom and the gap between two settings: a line in the middle of each gap,
/// a band over every other setting from the second, reaching half a gap past it either side.
#[derive(Debug, PartialEq)]
pub struct Marks {
    pub lines: Vec<f32>,
    pub bands: Vec<(f32, f32)>,
}

pub fn marks(rows: SettingRows, tops: &[f32], bottom: f32, gap: f32) -> Marks {
    let half = gap * 0.5;
    // one setting alone needs no split
    if tops.len() < 2 {
        return Marks {
            lines: Vec::new(),
            bands: Vec::new(),
        };
    }
    let lines = if rows.lines() {
        tops.iter().skip(1).map(|top| top - half).collect()
    } else {
        Vec::new()
    };
    let bands = if rows.bands() {
        tops.iter()
            .enumerate()
            .skip(1)
            .step_by(2)
            .map(|(i, top)| {
                let end = tops.get(i + 1).map_or(bottom + half, |next| next - half);
                (top - half, end)
            })
            .collect()
    } else {
        Vec::new()
    };
    Marks { lines, bands }
}

/// One block's split: made before its settings are drawn (so its bands lie behind them),
/// told where each setting starts, and drawn once the block's size is known.
pub struct Split {
    rows: SettingRows,
    /// Places kept behind the settings, one a setting, for the bands.
    behind: Vec<egui::layers::ShapeIdx>,
    tops: Vec<f32>,
}

/// `grid` drawn as a block of `count` settings (at most), set apart as the option says;
/// `add` tells the [`Split`] as each setting starts.
pub fn grid<R>(
    ui: &mut egui::Ui,
    grid: egui::Grid,
    count: usize,
    add: impl FnOnce(&mut egui::Ui, &mut Split) -> R,
) -> R {
    let mut split = Split::begin(ui, count);
    let shown = grid.show(ui, |ui| add(ui, &mut split));
    split.end(ui, shown.response.rect);
    shown.inner
}

impl Split {
    /// Before a block of `count` settings is drawn in `ui`.
    pub fn begin(ui: &egui::Ui, count: usize) -> Self {
        let rows = rows(ui.ctx());
        let behind = if rows.bands() && count > 1 {
            (0..count / 2)
                .map(|_| ui.painter().add(egui::Shape::Noop))
                .collect()
        } else {
            Vec::new()
        };
        Self {
            rows,
            behind,
            tops: Vec::with_capacity(count),
        }
    }

    /// As a setting starts, `ui` being the block's own (a grid's, at the start of its row).
    pub fn setting(&mut self, ui: &egui::Ui) {
        self.tops.push(ui.cursor().min.y);
    }

    /// Once the block is drawn: `block` is where its settings are.
    pub fn end(self, ui: &egui::Ui, block: egui::Rect) {
        let spacing = ui.spacing().item_spacing;
        let marks = marks(self.rows, &self.tops, block.bottom(), spacing.y);
        // across the room the block is in, from half a gap left of its settings, so a changed
        // setting's bar is inside a band
        let left = block.left() - spacing.x * 0.5;
        let right = ui.max_rect().right().max(block.right());
        let x = egui::Rangef::new(left, right);
        let visuals = ui.visuals();
        let colour = visuals.widgets.noninteractive.bg_stroke.color;
        let painter = ui.painter();
        for y in marks.lines {
            painter.hline(x, y, egui::Stroke::new(1.0, colour));
        }
        for (place, (top, bottom)) in self.behind.into_iter().zip(marks.bands) {
            let band = egui::Rect::from_x_y_ranges(x, top..=bottom);
            painter.set(
                place,
                egui::Shape::rect_filled(band, 2.0, visuals.faint_bg_color),
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lines_go_in_the_gaps_between_settings_and_not_above_the_first() {
        let m = marks(SettingRows::Lines, &[0.0, 50.0, 80.0], 120.0, 4.0);
        assert_eq!(m.lines, [48.0, 78.0]);
        assert_eq!(m.bands, [] as [(f32, f32); 0]);
    }

    #[test]
    fn bands_shade_every_other_setting_from_the_second_reaching_into_the_gaps() {
        let m = marks(SettingRows::Bands, &[0.0, 50.0, 80.0, 100.0], 140.0, 4.0);
        assert_eq!(m.lines, [] as [f32; 0]);
        // the second up to the third's gap, the fourth down past the block's bottom
        assert_eq!(m.bands, [(48.0, 78.0), (98.0, 142.0)]);
    }

    #[test]
    fn both_draws_lines_and_bands_and_none_draws_nothing() {
        let tops = [0.0, 50.0];
        let both = marks(SettingRows::Both, &tops, 70.0, 4.0);
        assert_eq!((both.lines.len(), both.bands.len()), (1, 1));
        assert_eq!(
            marks(SettingRows::Off, &tops, 70.0, 4.0),
            Marks {
                lines: vec![],
                bands: vec![]
            }
        );
    }

    #[test]
    fn a_lone_setting_is_not_split() {
        let m = marks(SettingRows::Both, &[0.0], 30.0, 4.0);
        assert!(m.lines.is_empty() && m.bands.is_empty());
    }

    #[test]
    fn lines_are_what_a_new_install_has() {
        assert_eq!(SettingRows::default(), SettingRows::Lines);
    }
}
