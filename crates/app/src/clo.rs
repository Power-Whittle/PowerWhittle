//! The Cut List Optimizer add-on, seen from the app: whether it is installed, the request
//! PowerWhittle sends it (the job's cut list, the add-on's settings and the machine's bed), and
//! running it in the background. The window is [`window`]; the plan it answers with is
//! [`plan`].

pub mod area_editor;
pub mod diagram;
pub mod photo;
pub mod plan;
pub mod send;
pub mod slab_editor;
pub mod window;

pub use csv::plan_csv;
mod csv;

use powerwhittle_core::cut_list::{CutList, CutSettings};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::mpsc;

/// The add-on's id: its folder under the add-ons folder.
pub const ADDON_ID: &str = "clo";
/// The gap left between CNC parts when no Profile bit says otherwise: 1/4 in.
pub const DEFAULT_BIT: f64 = 6.35;

/// The add-on's program file name on this system.
pub fn program_name() -> String {
    format!("powerwhittle-clo{}", std::env::consts::EXE_SUFFIX)
}

/// The installed add-on's program in `addons` (the add-ons folder), if it is there.
pub fn find(addons: &Path) -> Option<PathBuf> {
    let program = addons.join(ADDON_ID).join(program_name());
    program.is_file().then_some(program)
}

/// What the add-on is asked: the cut list as it is, the settings with the bit decided, and the
/// usable bed (the machine's bed, X by Y, mm; `None` when the machine gives none).
pub fn request(
    list: &CutList,
    settings: &CutSettings,
    bit: f64,
    bed: Option<(f64, f64)>,
) -> serde_json::Value {
    let mut s = serde_json::to_value(settings).expect("settings serialise");
    s["bit_diameter"] = serde_json::json!(settings.bit_diameter.unwrap_or(bit));
    // a sheet's photo (and how a slab was found on it) stays with the cut list: the add-on
    // gets its areas and outline only
    let mut stock = serde_json::to_value(&list.stock).expect("stock serialises");
    if let Some(rows) = stock.as_array_mut() {
        for row in rows {
            if let Some(row) = row.as_object_mut() {
                row.remove("photo");
                row.remove("slab");
            }
        }
    }
    let mut out = serde_json::json!({
        "pieces": list.pieces,
        "stock": stock,
        "settings": s,
    });
    if let Some((length, width)) = bed.filter(|(l, w)| *l > 0.0 && *w > 0.0) {
        out["bed"] = serde_json::json!({ "length": length, "width": width });
    }
    out
}

/// Whether `plan` came from an add-on too old to have read the areas (format 2) or slab
/// outlines (format 3) `list` has.
pub fn missed_areas(list: &CutList, plan: &plan::Plan) -> bool {
    let areas = list.stock.iter().any(|s| !s.areas.is_empty());
    let outlines = list.stock.iter().any(|s| !s.outline.is_empty());
    (plan.format < 2 && areas) || (plan.format < 3 && outlines)
}

/// Runs `program` on `request`, waiting for its plan; what it said on failure is the error.
pub fn run(program: &Path, request: &serde_json::Value) -> Result<plan::Plan, String> {
    let mut command = std::process::Command::new(program);
    command
        .arg("optimize")
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped());
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        command.creation_flags(CREATE_NO_WINDOW);
    }
    let mut child = command.spawn().map_err(|e| {
        format!(
            "cannot run the Cut List Optimizer ({}): {e}",
            program.display()
        )
    })?;
    let body = serde_json::to_vec(request).expect("a request serialises");
    if let Some(mut stdin) = child.stdin.take() {
        stdin
            .write_all(&body)
            .map_err(|e| format!("could not send the cut list: {e}"))?;
    }
    let finished = child
        .wait_with_output()
        .map_err(|e| format!("the Cut List Optimizer stopped: {e}"))?;
    if !finished.status.success() {
        let said = String::from_utf8_lossy(&finished.stderr).trim().to_owned();
        return Err(if said.is_empty() {
            format!(
                "the Cut List Optimizer stopped without saying why ({})",
                finished.status
            )
        } else {
            said
        });
    }
    serde_json::from_slice(&finished.stdout).map_err(|e| {
        format!("the Cut List Optimizer's answer could not be read ({e}): update the add-on")
    })
}

/// An optimize running in the background.
pub struct Running {
    answer: mpsc::Receiver<Result<plan::Plan, String>>,
}

impl Running {
    /// Starts the add-on on `request`; `ctx` is woken when it answers.
    pub fn start(
        program: PathBuf,
        request: serde_json::Value,
        ctx: &eframe::egui::Context,
    ) -> Result<Self, String> {
        let (send, answer) = mpsc::channel();
        let ctx = ctx.clone();
        powerwhittle_core::work::background("cut list optimizer", move || {
            let plan = powerwhittle_core::work::waiting(|| run(&program, &request));
            let _ = send.send(plan);
            ctx.request_repaint();
        })
        .map_err(|e| e.to_string())?;
        Ok(Self { answer })
    }

    /// The plan once there is one.
    pub fn answer(&self) -> Option<Result<plan::Plan, String>> {
        match self.answer.try_recv() {
            Ok(answer) => Some(answer),
            Err(mpsc::TryRecvError::Empty) => None,
            Err(mpsc::TryRecvError::Disconnected) => {
                Some(Err("the Cut List Optimizer stopped unexpectedly".into()))
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use powerwhittle_core::cut_list::{CutPiece, CutStock};

    fn list() -> CutList {
        CutList {
            pieces: vec![CutPiece {
                id: "p1".into(),
                name: "Side".into(),
                qty: 2,
                length: 762.0,
                width: 609.6,
                shape: Some(7),
                ..CutPiece::default()
            }],
            stock: vec![CutStock {
                id: "s1".into(),
                length: 2438.4,
                width: 1219.2,
                preset: "4 × 8 ft".into(),
                ..CutStock::default()
            }],
            ..CutList::default()
        }
    }

    #[test]
    fn the_request_carries_the_list_settings_and_bed() {
        let r = request(&list(), &CutSettings::default(), 6.35, Some((800.0, 400.0)));
        assert_eq!(r["pieces"][0]["id"], "p1");
        assert_eq!(r["pieces"][0]["qty"], 2);
        assert_eq!(r["pieces"][0]["grain"], "either");
        assert_eq!(r["pieces"][0]["cut_on"], "preference");
        assert_eq!(r["stock"][0]["grain"], "length");
        assert_eq!(r["settings"]["preference"], "either");
        assert_eq!(r["settings"]["optimize_for"][0], "least_waste");
        assert_eq!(r["settings"]["bit_diameter"], 6.35);
        assert_eq!(r["bed"]["length"], 800.0);
    }

    #[test]
    fn a_sheet_s_areas_go_to_the_add_on_but_never_its_photo() {
        let mut l = list();
        l.stock[0].areas.push(powerwhittle_core::cut_list::Area {
            x: 100.0,
            y: 100.0,
            length: 50.0,
            width: 30.0,
            kind: powerwhittle_core::cut_list::AreaKind::Keep,
            ..Default::default()
        });
        l.stock[0].photo = Some(powerwhittle_core::cut_list::SheetPhoto {
            jpeg: "AAAA".into(),
            ..Default::default()
        });
        let r = request(&l, &CutSettings::default(), 6.35, None);
        assert_eq!(r["stock"][0]["areas"][0]["kind"], "keep");
        assert_eq!(r["stock"][0]["areas"][0]["shape"], "rectangle");
        assert!(r["stock"][0].get("photo").is_none());
        assert_eq!(r["settings"]["area_margin"], 6.35);
        // an add-on that does not say its format is too old for them
        let old = plan::Plan::default();
        assert!(missed_areas(&l, &old));
        assert!(!missed_areas(&l, &plan::Plan { format: 2, ..old }));
    }

    #[test]
    fn a_slab_s_outline_goes_to_the_add_on_but_not_how_it_was_found() {
        let mut l = list();
        l.stock[0].outline = vec![[0.0, 10.0], [500.0, 0.0], [500.0, 300.0], [0.0, 290.0]];
        l.stock[0].slab = Some(powerwhittle_core::cut_list::Slab::default());
        let r = request(&l, &CutSettings::default(), 6.35, None);
        assert_eq!(r["stock"][0]["outline"][1][0], 500.0);
        assert!(r["stock"][0].get("slab").is_none());
        let old = plan::Plan {
            format: 2,
            ..plan::Plan::default()
        };
        assert!(missed_areas(&l, &old));
        assert!(!missed_areas(&l, &plan::Plan { format: 3, ..old }));
    }

    #[test]
    fn a_bit_set_in_the_settings_wins_and_no_bed_is_left_out() {
        let settings = CutSettings {
            bit_diameter: Some(3.175),
            ..CutSettings::default()
        };
        let r = request(&list(), &settings, 6.35, Some((0.0, 0.0)));
        assert_eq!(r["settings"]["bit_diameter"], 3.175);
        assert!(r.get("bed").is_none());
    }

    #[test]
    fn the_add_on_is_found_once_its_program_is_there() {
        let addons = std::env::temp_dir().join(format!("pw-clo-find-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&addons);
        assert_eq!(find(&addons), None);
        std::fs::create_dir_all(addons.join(ADDON_ID)).unwrap();
        std::fs::write(addons.join(ADDON_ID).join(program_name()), b"").unwrap();
        assert!(find(&addons).is_some());
        let _ = std::fs::remove_dir_all(&addons);
    }
}
