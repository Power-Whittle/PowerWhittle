//! The Cut List section: the plan Send to Job last put into the job, for the shop. A table of
//! the pieces, then each stock sheet drawn with its saw pieces, CNC blanks, offcuts, grain and
//! numbered saw cuts, and each blank drawn with its CNC parts. Sizes read as a shop tape does:
//! inches to the nearest 1/16, millimetres to the tenth.

use super::escape;
use powerwhittle_core::cut_list::plan::{Grain, Placement, Plan, Reason, Rect, Route};
use powerwhittle_core::cut_list::{Area, AreaKind, CutList, shop_size};
use powerwhittle_core::document::Units;
use std::fmt::Write as _;

const SHEET: &str = "#ded2be";
const SAW: &str = "#c9a66b";
const BLANK: &str = "#5a8db3";
const OFFCUT: &str = "#c8beaf";
const CUT: &str = "#e63c3c";
const SCRAP: &str = "#dc2828";
const KEEP: &str = "#1ea03c";
const EDGE: &str = "#6b3f1d";

/// The section for `list`'s plan, or nothing when it has none.
pub fn section(list: &CutList, units: Units) -> String {
    let Some(plan) = &list.plan else {
        return String::new();
    };
    let unit = match units {
        Units::Mm => "mm",
        Units::Inch => "in",
    };
    let mut h = String::from("<h2>Cut List</h2>");
    pieces(&mut h, list, plan, units, unit);
    for sheet in &plan.sheets {
        let stock = list.stock.iter().find(|s| s.id == sheet.stock);
        let what = stock.map_or_else(String::new, |s| s.title(units));
        let saw = sheet.pieces.len();
        let cnc: usize = sheet.blanks.iter().map(|b| b.parts.len()).sum();
        let _ = write!(
            h,
            "<h3>Sheet {}: {}</h3><p>{saw} on the table saw, {cnc} on the CNC, {} saw cuts \
             in the order numbered, {:.0}% scrap</p>",
            sheet.number,
            escape(&what),
            sheet.cuts.len(),
            sheet.waste * 100.0,
        );
        let whole = Rect {
            x: 0.0,
            y: 0.0,
            length: sheet.size.length,
            width: sheet.size.width,
        };
        let mut svg = Svg::new(&whole);
        svg.rect(&whole, SHEET);
        for o in &sheet.offcuts {
            svg.rect(o, OFFCUT);
        }
        for p in &sheet.pieces {
            svg.part(p, &title(list, p), units, SAW);
        }
        for b in &sheet.blanks {
            svg.rect(&b.at, BLANK);
            svg.label(
                &b.at,
                &format!("Blank {}", b.label),
                &shop_size(b.at.length, b.at.width, units),
            );
        }
        svg.grain(&whole, sheet.grain);
        svg.marks(&sheet.kept, stock.map_or(&[][..], |s| &s.areas[..]));
        svg.edge(stock.map_or(&[][..], |s| &s.outline[..]));
        for c in &sheet.cuts {
            svg.cut(c.order, (c.x1, c.y1), (c.x2, c.y2));
        }
        h.push_str(&svg.finish());
        if stock.is_some_and(|s| !s.outline.is_empty()) {
            h.push_str("<p>The heavy brown line is the slab's edge, bark trimmed off.</p>");
        }
        if stock.is_some_and(|s| !s.areas.is_empty()) {
            h.push_str(
                "<p>Hatched red: scrap (a knot or split), which cuts may run through. \
                 Outlined green: keep, which comes off whole.</p>",
            );
        }
        for b in &sheet.blanks {
            let _ = write!(
                h,
                "<h3>Blank {} on the CNC: {} {unit}</h3>",
                escape(&b.label),
                shop_size(b.at.length, b.at.width, units)
            );
            let at = Rect {
                x: 0.0,
                y: 0.0,
                ..b.at
            };
            let mut svg = Svg::new(&at);
            svg.rect(&at, BLANK);
            for p in &b.parts {
                svg.part(p, &title(list, p), units, SAW);
            }
            h.push_str(&svg.finish());
        }
    }
    if !plan.unplaced.is_empty() {
        h.push_str("<h3>Not placed</h3><ul>");
        for u in &plan.unplaced {
            let name = list
                .pieces
                .iter()
                .find(|p| p.id == u.piece)
                .map_or(u.piece.as_str(), |p| p.name.as_str());
            let _ = write!(
                h,
                "<li class=\"missing\">{} {}: {}</li>",
                escape(name),
                u.copy,
                why(u.reason)
            );
        }
        h.push_str("</ul>");
    }
    h
}

/// The pieces table: each piece's cut size and how many go to the saw and to the CNC.
fn pieces(h: &mut String, list: &CutList, plan: &Plan, units: Units, unit: &str) {
    let _ = write!(
        h,
        "<table><tr><th>Piece</th><th>How many</th><th>Cut size ({unit})</th>\
         <th>Table saw</th><th>CNC</th></tr>"
    );
    let all: Vec<&Placement> = plan
        .sheets
        .iter()
        .flat_map(|s| {
            s.pieces
                .iter()
                .chain(s.blanks.iter().flat_map(|b| &b.parts))
        })
        .collect();
    for piece in &list.pieces {
        let mine: Vec<_> = all.iter().filter(|p| p.piece == piece.id).collect();
        let size = mine
            .first()
            .map_or_else(String::new, |p| shop_size(p.cut.length, p.cut.width, units));
        let on = |r: Route| mine.iter().filter(|p| p.route == r).count();
        let _ = write!(
            h,
            "<tr><td>{}</td><td>{}</td><td>{size}</td><td>{}</td><td>{}</td></tr>",
            escape(&piece.name),
            piece.qty,
            on(Route::Saw),
            on(Route::Cnc),
        );
    }
    h.push_str("</table>");
}

/// A piece's name on the drawings, with which copy when there are several.
fn title(list: &CutList, p: &Placement) -> String {
    match list.pieces.iter().find(|piece| piece.id == p.piece) {
        Some(piece) if piece.qty > 1 => format!("{} {}", piece.name, p.copy),
        Some(piece) => piece.name.clone(),
        None => p.piece.clone(),
    }
}

fn why(reason: Reason) -> &'static str {
    match reason {
        Reason::NoStock => "no stock of its material and thickness",
        Reason::TooBigForStock => "bigger than all of its stock",
        Reason::OutOfStock => "didn't fit in the stock there is",
        Reason::TooBigForBed => "too big for the machine's bed",
        Reason::NoSize => "no size once its banding is taken off",
        Reason::Other => "update PowerWhittle to see why",
    }
}

/// An SVG drawing in sheet millimetres, Y up as the job is.
struct Svg {
    out: String,
    height: f64,
    /// Text size, so labels read the same on a big sheet and a small blank.
    text: f64,
}

impl Svg {
    fn new(area: &Rect) -> Self {
        let text = area.length.max(area.width) / 45.0;
        Self {
            out: format!(
                "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 {:.1} {:.1}\" \
                 font-family=\"sans-serif\" text-anchor=\"middle\">",
                area.length, area.width
            ),
            height: area.width,
            text,
        }
    }

    fn y(&self, y: f64) -> f64 {
        self.height - y
    }

    fn rect(&mut self, r: &Rect, fill: &str) {
        let _ = write!(
            self.out,
            "<rect x=\"{:.1}\" y=\"{:.1}\" width=\"{:.1}\" height=\"{:.1}\" fill=\"{fill}\" \
             stroke=\"#555\" stroke-width=\"{:.2}\"/>",
            r.x,
            self.y(r.y + r.width),
            r.length,
            r.width,
            self.text / 10.0,
        );
    }

    fn part(&mut self, p: &Placement, name: &str, units: Units, fill: &str) {
        self.rect(&p.at, fill);
        self.label(&p.at, name, &shop_size(p.cut.length, p.cut.width, units));
    }

    /// A name and size in the middle of `r`, when they fit.
    fn label(&mut self, r: &Rect, name: &str, size: &str) {
        if r.width < self.text * 1.5 || r.length < self.text * 3.0 {
            return;
        }
        let (x, y) = (r.x + r.length / 2.0, self.y(r.y + r.width / 2.0));
        let two = r.width >= self.text * 3.0;
        let name_y = if two {
            y - self.text * 0.2
        } else {
            y + self.text * 0.35
        };
        let _ = write!(
            self.out,
            "<text x=\"{x:.1}\" y=\"{name_y:.1}\" font-size=\"{:.1}\">{}</text>",
            self.text,
            escape(name)
        );
        if two {
            let _ = write!(
                self.out,
                "<text x=\"{x:.1}\" y=\"{:.1}\" font-size=\"{:.1}\">{}</text>",
                y + self.text * 1.0,
                self.text * 0.8,
                escape(size)
            );
        }
    }

    /// Faint lines the way the grain runs.
    fn grain(&mut self, area: &Rect, grain: Grain) {
        let step = self.text * 1.2;
        let mut at = step / 2.0;
        match grain {
            Grain::None => {}
            Grain::Length => {
                while at < area.width {
                    let y = self.y(at);
                    let _ = write!(
                        self.out,
                        "<line x1=\"0\" y1=\"{y:.1}\" x2=\"{:.1}\" y2=\"{y:.1}\" stroke=\"#000\" \
                         stroke-opacity=\".12\" stroke-width=\"{:.2}\"/>",
                        area.length,
                        self.text / 12.0
                    );
                    at += step;
                }
            }
            Grain::Width => {
                while at < area.length {
                    let _ = write!(
                        self.out,
                        "<line x1=\"{at:.1}\" y1=\"0\" x2=\"{at:.1}\" y2=\"{:.1}\" stroke=\"#000\" \
                         stroke-opacity=\".12\" stroke-width=\"{:.2}\"/>",
                        area.width,
                        self.text / 12.0
                    );
                    at += step;
                }
            }
        }
    }

    /// What comes off whole (dashed green) and the sheet's areas.
    fn marks(&mut self, kept: &[Rect], areas: &[Area]) {
        for k in kept {
            self.outline(k, KEEP);
        }
        for a in areas {
            self.area(a);
        }
    }

    /// A slab's edge, as a heavy brown line; nothing when there is none.
    fn edge(&mut self, outline: &[[f64; 2]]) {
        if outline.len() < 3 {
            return;
        }
        let points: Vec<String> = outline
            .iter()
            .map(|[x, y]| format!("{x:.1},{:.1}", self.y(*y)))
            .collect();
        let _ = write!(
            self.out,
            "<polygon points=\"{}\" fill=\"none\" stroke=\"{EDGE}\" stroke-width=\"{:.2}\"/>",
            points.join(" "),
            self.text / 4.0,
        );
    }

    /// A rectangle's edge only.
    fn outline(&mut self, r: &Rect, colour: &str) {
        let _ = write!(
            self.out,
            "<rect x=\"{:.1}\" y=\"{:.1}\" width=\"{:.1}\" height=\"{:.1}\" fill=\"none\" \
             stroke=\"{colour}\" stroke-dasharray=\"{:.1}\" stroke-width=\"{:.2}\"/>",
            r.x,
            self.y(r.y + r.width),
            r.length,
            r.width,
            self.text / 2.0,
            self.text / 10.0,
        );
    }

    /// An area of the sheet: scrap hatched red, keep outlined green, with its label.
    fn area(&mut self, a: &Area) {
        let colour = match a.kind {
            AreaKind::Scrap => SCRAP,
            AreaKind::Keep => KEEP,
        };
        let line = self.text / 8.0;
        if a.kind == AreaKind::Scrap {
            for [(x1, y1), (x2, y2)] in a.hatch(self.text / 2.0) {
                let _ = write!(
                    self.out,
                    "<line x1=\"{x1:.1}\" y1=\"{:.1}\" x2=\"{x2:.1}\" y2=\"{:.1}\" \
                     stroke=\"{colour}\" stroke-width=\"{line:.2}\"/>",
                    self.y(y1),
                    self.y(y2),
                );
            }
        }
        let points: Vec<String> = a
            .outline(48)
            .into_iter()
            .map(|(x, y)| format!("{x:.1},{:.1}", self.y(y)))
            .collect();
        let _ = write!(
            self.out,
            "<polygon points=\"{}\" fill=\"none\" stroke=\"{colour}\" stroke-width=\"{:.2}\"/>",
            points.join(" "),
            line * 2.0,
        );
        if !a.label.is_empty() {
            let _ = write!(
                self.out,
                "<text x=\"{:.1}\" y=\"{:.1}\" font-size=\"{:.1}\" fill=\"{colour}\">{}</text>",
                a.x,
                self.y(a.y) + self.text * 0.35,
                self.text * 0.8,
                escape(&a.label),
            );
        }
    }

    /// A saw cut in red, its number beside where it starts.
    fn cut(&mut self, order: u32, (x1, y1): (f64, f64), (x2, y2): (f64, f64)) {
        let _ = write!(
            self.out,
            "<line x1=\"{x1:.1}\" y1=\"{:.1}\" x2=\"{x2:.1}\" y2=\"{:.1}\" stroke=\"{CUT}\" \
             stroke-width=\"{:.2}\"/><text x=\"{:.1}\" y=\"{:.1}\" font-size=\"{:.1}\" \
             fill=\"{CUT}\" font-weight=\"bold\">{order}</text>",
            self.y(y1),
            self.y(y2),
            self.text / 4.0,
            x1 + self.text * 0.7,
            self.y(y1) + self.text * 1.1,
            self.text * 0.9,
        );
    }

    fn finish(mut self) -> String {
        self.out.push_str("</svg>");
        self.out
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use powerwhittle_core::cut_list::plan::{Sheet, Size};
    use powerwhittle_core::cut_list::{AreaShape, CutStock, SheetPhoto};

    #[test]
    fn a_sheet_s_areas_are_drawn_but_never_its_photo() {
        let list = CutList {
            stock: vec![CutStock {
                id: "s1".into(),
                areas: vec![
                    Area {
                        x: 500.0,
                        y: 300.0,
                        length: 80.0,
                        width: 40.0,
                        angle: 20.0,
                        label: "knot".into(),
                        ..Area::default()
                    },
                    Area {
                        kind: AreaKind::Keep,
                        shape: AreaShape::Ellipse,
                        x: 1500.0,
                        y: 600.0,
                        length: 300.0,
                        width: 200.0,
                        ..Area::default()
                    },
                ],
                photo: Some(SheetPhoto {
                    jpeg: "PHOTOBYTES".into(),
                    ..SheetPhoto::default()
                }),
                ..CutStock::default()
            }],
            plan: Some(Plan {
                sheets: vec![Sheet {
                    stock: "s1".into(),
                    number: 1,
                    size: Size {
                        length: 2440.0,
                        width: 1220.0,
                    },
                    kept: vec![Rect {
                        x: 1340.0,
                        y: 490.0,
                        length: 320.0,
                        width: 220.0,
                    }],
                    ..Sheet::default()
                }],
                ..Plan::default()
            }),
            ..CutList::default()
        };
        let h = section(&list, Units::Mm);
        assert!(h.contains("<line x1=") && h.contains(SCRAP));
        assert!(h.contains("<polygon points=") && h.contains(KEEP));
        assert!(h.contains(">knot</text>") && h.contains("Hatched red: scrap"));
        assert!(!h.contains("PHOTOBYTES"));
        assert!(!h.contains(EDGE), "a sheet has no slab edge");
        let mut slab = list;
        slab.stock[0].outline = vec![[0.0, 100.0], [2440.0, 0.0], [2440.0, 1220.0], [0.0, 1120.0]];
        let h = section(&slab, Units::Mm);
        assert!(h.contains(EDGE) && h.contains("the slab's edge"));
    }
}
