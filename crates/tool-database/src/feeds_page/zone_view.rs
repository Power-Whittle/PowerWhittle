//! The safe zone drawn: feed across, spindle speed up, in magenta hairlines on a pale card
//! (the same in the light and dark themes), with its key under it.

use super::view::Look;
use super::zone::{Dot, Zone};
use super::{FeedsPage, words};
use eframe::egui::{self, Align2, Color32, Pos2, Rect, Shape, Stroke, Vec2};
use powerwhittle_bug_report::hint::HoverHint;
use powerwhittle_core::document::Units;
use powerwhittle_core::feeds_speeds::Pick;
use powerwhittle_i18n::tr;

const INK: Color32 = Color32::from_rgb(0xB0, 0x18, 0x7E);
const CARD: Color32 = Color32::from_rgb(0xFB, 0xFA, 0xF7);

/// The chart's most width and its height, in rows of the theme's interactive height.
const WIDE_ROWS: f32 = 30.0;
const HIGH_ROWS: f32 = 15.0;
/// Hairline widths, and the space between the hatching's lines.
const THIN: f32 = 0.6;
const EDGE: f32 = 1.0;
const HATCH: f32 = 7.0;
/// A dot's radius, and the tried material's.
const DOT: f32 = 3.5;
const DOT_TRIED: f32 = 5.0;
/// About how many numbers each axis has.
const TICKS: f64 = 6.0;

/// The chart and its key; a click on a dot tries that material.
pub(super) fn show(ui: &mut egui::Ui, page: &mut FeedsPage, look: &Look) {
    let Some(zone) = page.zone(look.tools, look.limits) else {
        return;
    };
    ui.label(tr!("feeds-zone", bit = page.bit.clone()))
        .on_hover_hint(tr!("feeds-zone.tooltip"));
    ui.label(tr!("feeds-zone-about", material = zone.material.clone()));
    let row = ui.spacing().interact_size.y;
    let size = egui::vec2(ui.available_width().min(row * WIDE_ROWS), row * HIGH_ROWS);
    // the bars under it do the same from the keyboard, so Tab skips the picture
    let (rect, response) = ui.allocate_exact_size(size, egui::Sense::CLICK);
    let said = tr!(
        "feeds-zone-read",
        bit = page.bit.clone(),
        material = zone.material.clone()
    );
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Image, true, &said));
    let chart = Chart::new(ui, rect, &zone, look.units);
    if ui.is_rect_visible(rect) {
        chart.draw();
    }
    let near = response.hover_pos().and_then(|at| chart.dot_at(at, row));
    if let Some(dot) = near {
        if response.clicked() {
            page.pick = Pick::Materials(vec![dot.name.clone()]);
        }
        response.on_hover_hint(tr!(
            "feeds-zone-dot",
            material = dot.name.clone(),
            feed = look.units.feed(dot.feed, 0),
            rpm = format!("{:.0}", dot.rpm_after)
        ));
    }
    key(ui, &zone, look.units);
}

/// What the marks mean, and what is too far off to show.
fn key(ui: &mut egui::Ui, zone: &Zone, units: Units) {
    ui.horizontal_wrapped(|ui| {
        entry(ui, tr!("feeds-zone-key-safe"), |p, r| {
            p.rect_filled(r, 0.0, CARD);
            let corners = [
                r.left_top(),
                r.right_top(),
                r.right_bottom(),
                r.left_bottom(),
            ];
            p.extend(hatching(&corners, HATCH / 2.0));
            p.rect_stroke(r, 0.0, Stroke::new(EDGE, INK), egui::StrokeKind::Inside);
        });
        entry(ui, tr!("feeds-zone-key-target"), |p, r| {
            p.extend(target_line([r.left_center(), r.right_center()]));
        });
        entry(ui, tr!("feeds-zone-key-dot"), |p, r| {
            p.circle_filled(r.center(), DOT, INK);
        });
        if zone.dots.iter().any(|d| d.hollow) {
            entry(ui, tr!("feeds-zone-key-hollow"), |p, r| {
                p.circle(r.center(), DOT, CARD, Stroke::new(EDGE, INK));
            });
        }
        if zone.tried.is_some() {
            entry(ui, tr!("feeds-zone-key-square"), |p, r| {
                p.rect_filled(square(r.center()), 0.0, INK);
            });
        }
        if zone.shows_power() {
            entry(ui, tr!("feeds-zone-key-power"), |p, r| {
                p.extend(power_line(&[r.left_center(), r.right_center()]));
            });
        }
    });
    if !zone.shows_power() {
        ui.weak(tr!("feeds-zone-power-far"));
    }
    if zone.limits.max_feed > 0.0 && !zone.shows_max_feed() {
        let feed = units.feed(zone.limits.max_feed, 0);
        ui.weak(tr!("feeds-zone-feed-far", feed = feed));
    }
}

/// One entry of the key: its mark, then its words.
fn entry(ui: &mut egui::Ui, text: String, mark: impl FnOnce(&egui::Painter, Rect)) {
    let high = ui.text_style_height(&egui::TextStyle::Body);
    let (rect, _) = ui.allocate_exact_size(egui::vec2(high * 1.8, high), egui::Sense::empty());
    // on its own piece of the card, so it reads in the dark theme too
    ui.painter().rect_filled(rect, 2.0, CARD);
    mark(ui.painter(), rect.shrink(3.0));
    ui.label(text);
}

/// The chart's place on screen and what it draws.
struct Chart<'a> {
    painter: egui::Painter,
    font: egui::FontId,
    /// The card, and the frame the axes run along.
    card: Rect,
    frame: Rect,
    zone: &'a Zone,
    units: Units,
}

impl<'a> Chart<'a> {
    fn new(ui: &egui::Ui, card: Rect, zone: &'a Zone, units: Units) -> Self {
        let font = egui::TextStyle::Small.resolve(ui.style());
        let line = font.size * 1.5;
        let frame = Rect::from_min_max(
            card.min + egui::vec2(line * 4.2, line),
            card.max - egui::vec2(line, line * 2.6),
        );
        Self {
            painter: ui.painter_at(card),
            font,
            card,
            frame,
            zone,
            units,
        }
    }

    /// Where a feed and spindle speed are on screen.
    #[expect(clippy::cast_possible_truncation, reason = "screen points")]
    fn at(&self, feed: f64, rpm: f64) -> Pos2 {
        let across = (feed / self.zone.feed_top) as f32;
        let up = (rpm / self.zone.rpm_top) as f32;
        egui::pos2(
            self.frame.left() + across * self.frame.width(),
            self.frame.bottom() - up * self.frame.height(),
        )
    }

    /// The dot nearest `at`, within half a `row` of it.
    fn dot_at(&self, at: Pos2, row: f32) -> Option<&'a Dot> {
        let off = |d: &Dot| self.at(d.feed, d.rpm).distance(at);
        self.zone
            .dots
            .iter()
            .filter(|d| off(d) < row / 2.0)
            .min_by(|a, b| off(a).total_cmp(&off(b)))
    }

    fn draw(&self) {
        self.painter.rect_filled(self.card, 4.0, CARD);
        self.axes();
        let corners: Vec<Pos2> = (self.zone.safe.iter())
            .map(|[feed, rpm]| self.at(*feed, *rpm))
            .collect();
        self.painter.extend(hatching(&corners, HATCH));
        self.painter
            .add(Shape::closed_line(corners, Stroke::new(EDGE, INK)));
        self.rays();
        self.machine();
        self.power();
        for dot in &self.zone.dots {
            if self.zone.tried.as_ref() != Some(&dot.name) {
                self.dot(dot, DOT);
            }
        }
        self.tried();
    }

    /// `text` on a piece of the card, so the hatching doesn't run through it.
    fn text(&self, at: Pos2, anchor: Align2, text: String, ink: Color32) {
        let galley = self.painter.layout_no_wrap(text, self.font.clone(), ink);
        let rect = anchor.anchor_size(at, galley.size());
        // inside the card, however long the words are in another language
        let over = (rect.right() - self.card.right()).max(0.0);
        let rect = rect.translate(egui::vec2(-over, 0.0));
        self.painter
            .rect_filled(rect.expand(1.0), 1.0, CARD.gamma_multiply(0.85));
        self.painter.galley(rect.min, galley, ink);
    }

    fn axes(&self) {
        let faint = Stroke::new(THIN, INK.gamma_multiply(0.3));
        let grid = |a, b| Shape::dashed_line(&[a, b], faint, 2.0, 4.0);
        let gap = self.font.size * 0.4;
        let per = self.units.per();
        for feed in ticks(self.zone.feed_top / per) {
            let foot = self.at(feed * per, 0.0);
            self.painter
                .extend(grid(foot, egui::pos2(foot.x, self.frame.top())));
            let foot = foot + egui::vec2(0.0, gap);
            self.text(foot, Align2::CENTER_TOP, feed.to_string(), INK);
        }
        for rpm in ticks(self.zone.rpm_top) {
            let side = self.at(0.0, rpm);
            self.painter
                .extend(grid(side, egui::pos2(self.frame.right(), side.y)));
            let side = side - egui::vec2(gap, 0.0);
            self.text(side, Align2::RIGHT_CENTER, format!("{rpm:.0}"), INK);
        }
        let frame = Stroke::new(THIN, INK);
        self.painter
            .rect_stroke(self.frame, 0.0, frame, egui::StrokeKind::Middle);
        let unit = format!("{}/min", self.units.suffix());
        self.text(
            egui::pos2(self.frame.center().x, self.card.bottom() - gap),
            Align2::CENTER_BOTTOM,
            tr!("feeds-zone-across", unit = unit),
            INK,
        );
        let up = (self.painter).layout_no_wrap(tr!("feeds-zone-up"), self.font.clone(), INK);
        let start = egui::pos2(
            self.card.left() + gap,
            self.frame.center().y + up.size().x / 2.0,
        );
        self.painter.add(
            egui::epaint::TextShape::new(start, up, INK).with_angle(-std::f32::consts::FRAC_PI_2),
        );
    }

    /// The thinnest, target and thickest chip loads: each a line from a standstill.
    fn rays(&self) {
        let [least, target, most] = self.zone.feed_per_rev;
        let end = |per_rev: f64| {
            let rpm = self.zone.rpm_top.min(self.zone.feed_top / per_rev);
            self.at(rpm * per_rev, rpm)
        };
        let start = self.at(0.0, 0.0);
        let faint = Stroke::new(THIN, INK.gamma_multiply(0.7));
        for per_rev in [least, most] {
            let ray = [start, end(per_rev)];
            self.painter
                .extend(Shape::dashed_line(&ray, faint, 1.5, 3.0));
        }
        self.painter.extend(target_line([start, end(target)]));
        // beside its line, under the zone where there is room
        let rpm = self.zone.limits.min_rpm * 0.55;
        let chip = words::chip_load(self.zone.chip_target, self.units);
        self.text(
            self.at(rpm * target, rpm) + egui::vec2(self.font.size * 0.6, 0.0),
            Align2::LEFT_CENTER,
            tr!("feeds-zone-target", chip = chip),
            INK,
        );
    }

    /// The machine's slowest and fastest spindle speeds, and its fastest feed.
    fn machine(&self) {
        let line = Stroke::new(THIN, INK.gamma_multiply(0.6));
        let limits = &self.zone.limits;
        let gap = egui::vec2(self.font.size * 0.4, -self.font.size * 0.2);
        for (rpm, name) in [
            (limits.min_rpm, tr!("feeds-zone-slowest")),
            (limits.max_rpm, tr!("feeds-zone-fastest")),
        ] {
            let ends = [self.at(0.0, rpm), self.at(self.zone.feed_top, rpm)];
            self.painter
                .extend(Shape::dashed_line(&ends, line, 6.0, 3.0));
            self.text(ends[0] + gap, Align2::LEFT_BOTTOM, name, INK);
        }
        if self.zone.shows_max_feed() {
            let ends = [
                self.at(limits.max_feed, 0.0),
                self.at(limits.max_feed, self.zone.rpm_top),
            ];
            self.painter
                .extend(Shape::dashed_line(&ends, line, 6.0, 3.0));
            let foot = ends[0] + egui::vec2(-gap.x, gap.y);
            self.text(foot, Align2::RIGHT_BOTTOM, tr!("feeds-zone-max-feed"), INK);
        }
    }

    /// Where the spindle's power runs out at the bit's depth per pass.
    fn power(&self) {
        if !self.zone.shows_power() {
            return;
        }
        let line: Vec<Pos2> = (0..=40)
            .map(|i| self.zone.rpm_top * f64::from(i) / 40.0)
            .filter_map(|rpm| Some((self.zone.power_feed(rpm)?, rpm)))
            .take_while(|(feed, _)| *feed <= self.zone.feed_top)
            .map(|(feed, rpm)| self.at(feed, rpm))
            .collect();
        self.painter.extend(power_line(&line));
    }

    fn dot(&self, dot: &Dot, radius: f32) {
        let fill = if dot.hollow { CARD } else { INK };
        self.painter
            .circle(self.at(dot.feed, dot.rpm), radius, fill, (1.2, INK));
    }

    /// The material tried: named, with a square where the safety margin leaves it.
    fn tried(&self) {
        let tried = self.zone.tried.as_ref();
        let Some(dot) = self.zone.dots.iter().find(|d| Some(&d.name) == tried) else {
            return;
        };
        let (from, to) = (self.at(dot.feed, dot.rpm), self.at(dot.feed, dot.rpm_after));
        self.painter.line_segment([from, to], (EDGE, INK));
        self.painter.rect_filled(square(to), 0.0, INK);
        self.dot(dot, DOT_TRIED);
        // below it, as the other dots run up and to the right
        let beside = from + egui::vec2(DOT_TRIED * 2.0, DOT_TRIED);
        self.text(beside, Align2::LEFT_TOP, dot.name.clone(), INK);
    }
}

fn square(middle: Pos2) -> Rect {
    Rect::from_center_size(middle, Vec2::splat(DOT * 2.0))
}

/// The target chip load's line: long and short dashes in turn.
fn target_line(ends: [Pos2; 2]) -> Vec<Shape> {
    let line = Stroke::new(EDGE, INK);
    Shape::dashed_line_with_offset(&ends, line, &[8.0, 2.0], &[3.0, 3.0], 0.0)
}

/// The power limit's line: dots.
fn power_line(points: &[Pos2]) -> Vec<Shape> {
    Shape::dotted_line(points, INK, 4.0, 1.0)
}

/// Slanted hairlines `apart` across the shape with these corners (one that bulges everywhere).
fn hatching(corners: &[Pos2], apart: f32) -> Vec<Shape> {
    let along = |p: &Pos2| p.x + p.y;
    let least = corners.iter().map(along).fold(f32::INFINITY, f32::min);
    let most = corners.iter().map(along).fold(f32::NEG_INFINITY, f32::max);
    let line = Stroke::new(THIN, INK.gamma_multiply(0.45));
    let mut out = vec![];
    let mut sum = least + apart;
    while sum < most {
        let mut ends = vec![];
        for (i, a) in corners.iter().enumerate() {
            let b = &corners[(i + 1) % corners.len()];
            let (from, to) = (along(a), along(b));
            if (from <= sum) != (to <= sum) {
                ends.push(a.lerp(*b, (sum - from) / (to - from)));
            }
        }
        if let [a, b] = ends[..] {
            out.push(Shape::line_segment([a, b], line));
        }
        sum += apart;
    }
    out
}

/// Round numbers from 0 to `top`, about [`TICKS`] of them.
fn ticks(top: f64) -> Vec<f64> {
    let rough = top / TICKS;
    if !rough.is_finite() || rough <= 0.0 {
        return vec![];
    }
    let ten = 10f64.powf(rough.log10().floor());
    let step = [1.0, 2.0, 5.0, 10.0]
        .map(|n| n * ten)
        .into_iter()
        .find(|s| *s >= rough)
        .unwrap_or(rough);
    (0..20)
        .map(|i| f64::from(i) * step)
        .take_while(|at| *at <= top)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_axes_have_round_numbers() {
        assert_eq!(
            ticks(26400.0),
            [0.0, 5000.0, 10000.0, 15000.0, 20000.0, 25000.0]
        );
        assert_eq!(ticks(95.0), [0.0, 20.0, 40.0, 60.0, 80.0]);
        assert!(ticks(0.0).is_empty() && ticks(f64::NAN).is_empty());
    }

    #[test]
    fn hatching_stays_inside_and_a_flat_shape_has_none() {
        let corners = [
            egui::pos2(0.0, 0.0),
            egui::pos2(30.0, 0.0),
            egui::pos2(20.0, 20.0),
        ];
        let lines = hatching(&corners, 5.0);
        assert!(lines.len() > 4);
        let all = Rect::from_points(&corners).expand(0.01);
        for line in &lines {
            let Shape::LineSegment { points, .. } = line else {
                panic!("a line");
            };
            assert!(points.iter().all(|p| all.contains(*p)));
        }
        assert_eq!(hatching(&[egui::pos2(1.0, 1.0); 4], 5.0).len(), 0);
    }
}
