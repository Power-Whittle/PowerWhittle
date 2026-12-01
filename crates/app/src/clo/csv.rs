//! Export CSV: every piece the plan placed, one line each, for a spreadsheet: which sheet,
//! the table saw or the CNC (and which blank), its cut size, where it sits and whether it is
//! turned. Sizes are in the job's units, as a shop tape reads them.

use powerwhittle_core::cut_list::plan::{Placement, Plan, Route};
use powerwhittle_core::cut_list::{CutList, shop};
use powerwhittle_core::document::Units;
use std::fmt::Write as _;

/// The plan as CSV text, with a header line.
pub fn plan_csv(list: &CutList, plan: &Plan, units: Units) -> String {
    let unit = match units {
        Units::Mm => "mm",
        Units::Inch => "in",
    };
    let mut out = format!(
        "Piece,Copy,Sheet,Stock,Cut on,Blank,Length ({unit}),Width ({unit}),X ({unit}),Y ({unit}),Turned\n"
    );
    for sheet in &plan.sheets {
        let stock = list
            .stock
            .iter()
            .find(|s| s.id == sheet.stock)
            .map_or_else(String::new, |s| s.title(units));
        let mut line = |p: &Placement, blank: &str, (dx, dy): (f64, f64)| {
            let name = list
                .pieces
                .iter()
                .find(|piece| piece.id == p.piece)
                .map_or(p.piece.as_str(), |piece| piece.name.as_str());
            let on = match p.route {
                Route::Saw => "Table saw",
                Route::Cnc => "CNC",
            };
            let _ = writeln!(
                out,
                "{},{},{},{},{on},{},{},{},{},{},{}",
                field(name),
                p.copy,
                sheet.number,
                field(&stock),
                field(blank),
                field(&shop(p.cut.length, units)),
                field(&shop(p.cut.width, units)),
                field(&shop(p.at.x + dx, units)),
                field(&shop(p.at.y + dy, units)),
                if p.turned { "Yes" } else { "No" },
            );
        };
        for p in &sheet.pieces {
            line(p, "", (0.0, 0.0));
        }
        // a CNC part's place is given on the sheet, its blank's corner added
        for b in &sheet.blanks {
            for p in &b.parts {
                line(p, &b.label, (b.at.x, b.at.y));
            }
        }
    }
    out
}

/// A CSV field, quoted when it holds a comma, quote or line break.
fn field(text: &str) -> String {
    if text.contains([',', '"', '\n']) {
        format!("\"{}\"", text.replace('"', "\"\""))
    } else {
        text.to_owned()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use powerwhittle_core::cut_list::plan::{Blank, Rect, Sheet, Size};
    use powerwhittle_core::cut_list::{CutPiece, CutStock};

    #[test]
    fn every_placed_piece_is_a_line_in_the_job_s_units() {
        let inch = |v: f64| v * 25.4;
        let r = |x, y, l, w| Rect {
            x: inch(x),
            y: inch(y),
            length: inch(l),
            width: inch(w),
        };
        let part = |piece: &str, at: Rect, route, turned| Placement {
            piece: piece.into(),
            copy: 1,
            at,
            turned,
            route,
            cut: Size {
                length: at.length,
                width: at.width,
            },
        };
        let list = CutList {
            pieces: vec![
                CutPiece {
                    id: "a".into(),
                    name: "Shelf, long".into(),
                    ..CutPiece::default()
                },
                CutPiece {
                    id: "b".into(),
                    name: "Foot".into(),
                    ..CutPiece::default()
                },
            ],
            stock: vec![CutStock {
                id: "s".into(),
                preset: "4 × 8 ft".into(),
                ..CutStock::default()
            }],
            ..CutList::default()
        };
        let plan = Plan {
            sheets: vec![Sheet {
                stock: "s".into(),
                number: 1,
                pieces: vec![part("a", r(0.0, 0.0, 35.5, 11.25), Route::Saw, false)],
                blanks: vec![Blank {
                    label: "A".into(),
                    at: r(40.0, 0.0, 20.0, 10.0),
                    parts: vec![part("b", r(0.5, 0.5, 6.0, 3.0), Route::Cnc, true)],
                }],
                ..Sheet::default()
            }],
            ..Plan::default()
        };
        let csv = plan_csv(&list, &plan, Units::Inch);
        let lines: Vec<_> = csv.lines().collect();
        assert_eq!(lines.len(), 3);
        assert!(lines[0].starts_with("Piece,Copy,Sheet,Stock,Cut on,Blank,Length (in)"));
        assert_eq!(
            lines[1],
            "\"Shelf, long\",1,1,4 × 8 ft,Table saw,,35 1/2,11 1/4,0,0,No"
        );
        assert_eq!(lines[2], "Foot,1,1,4 × 8 ft,CNC,A,6,3,40 1/2,1/2,Yes");
    }
}
