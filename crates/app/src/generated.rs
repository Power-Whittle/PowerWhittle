//! The Generated library: everything PowerWhittle has made with a generator (borders,
//! ornament designs and whatever comes next), kept in one place that every tool can use and
//! the Library shows like any other folder. It lives in Documents/PowerWhittle/Generated;
//! what was made before the rename, in Documents/CutCraft/Generated, is still read.

use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::{Duration, Instant};

/// The folder under Documents that PowerWhittle saves what it makes in.
pub const DOCUMENTS_FOLDER: &str = "PowerWhittle";
/// The same folder before the rename, still read.
const OLD_DOCUMENTS_FOLDER: &str = "CutCraft";
/// The Generated library's folder inside it.
pub const GENERATED: &str = "Generated";

/// The person's Documents folder.
fn documents() -> Option<PathBuf> {
    let home = if cfg!(windows) {
        std::env::var_os("USERPROFILE")
    } else {
        std::env::var_os("HOME")
    }?;
    Some(PathBuf::from(home).join("Documents"))
}

/// The folder added to the Library for what PowerWhittle makes: Documents/PowerWhittle.
pub fn library_root() -> Option<PathBuf> {
    documents().map(|d| d.join(DOCUMENTS_FOLDER))
}

/// Every Generated folder under `documents`: the current one first, then the one from
/// before the rename.
pub fn roots_in(documents: &Path) -> Vec<PathBuf> {
    [DOCUMENTS_FOLDER, OLD_DOCUMENTS_FOLDER]
        .iter()
        .map(|f| documents.join(f).join(GENERATED))
        .collect()
}

/// The depth maps under `roots` (pictures, PNG), sorted by where they are; a tile's photo
/// and recipe are left out, as the Library leaves them out.
pub fn designs_in(roots: &[PathBuf]) -> Vec<PathBuf> {
    let mut found = Vec::new();
    for root in roots {
        walk(root, 0, &mut found);
    }
    found.sort();
    found
}

/// How deep the search goes below a Generated folder (Generated ▸ Ornament ▸ Leaves ▸ …).
const DEEPEST: usize = 4;

fn walk(dir: &Path, depth: usize, found: &mut Vec<PathBuf>) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            if depth < DEEPEST {
                walk(&path, depth + 1, found);
            }
        } else if path
            .extension()
            .and_then(|e| e.to_str())
            .is_some_and(|e| e.eq_ignore_ascii_case("png"))
        {
            found.push(path);
        }
    }
}

/// A design's name as the picker shows it: its folder and its name (`Borders ▸ Oak leaves`).
pub fn label(design: &Path) -> String {
    let name = design
        .file_stem()
        .map_or_else(String::new, |s| s.to_string_lossy().into_owned());
    match design
        .parent()
        .and_then(Path::file_name)
        .map(|f| f.to_string_lossy().into_owned())
    {
        Some(folder) if folder != GENERATED => format!("{folder} ▸ {name}"),
        _ => name,
    }
}

/// How long a look through the Generated folders is trusted before looking again.
const FRESH_FOR: Duration = Duration::from_secs(3);

/// The designs in the person's Generated library, looked for again every few seconds so a
/// new one shows up without a restart.
pub fn designs() -> Vec<PathBuf> {
    static SEEN: Mutex<Option<(Instant, Vec<PathBuf>)>> = Mutex::new(None);
    let mut seen = SEEN
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    if let Some((when, found)) = seen.as_ref()
        && when.elapsed() < FRESH_FOR
    {
        return found.clone();
    }
    let found = documents().map_or_else(Vec::new, |d| designs_in(&roots_in(&d)));
    *seen = Some((Instant::now(), found.clone()));
    found
}

/// An `x-kind: generated` field: a drop-down of the Generated library's designs, holding the
/// chosen one's file.
pub fn pick(ui: &mut egui::Ui, value: &mut serde_json::Value) -> bool {
    let before = value.as_str().unwrap_or_default().to_owned();
    let mut chosen = before.clone();
    let designs = designs();
    let shown = if chosen.is_empty() {
        powerwhittle_i18n::t!("(pick a design)")
    } else {
        label(Path::new(&chosen))
    };
    egui::ComboBox::from_id_salt(ui.next_auto_id())
        .selected_text(shown)
        .show_ui(ui, |ui| {
            if designs.is_empty() {
                ui.weak(powerwhittle_i18n::t!(
                    "No designs yet. Generate Border makes them, or save a depth map in Documents ▸ PowerWhittle ▸ Generated"
                ));
            }
            for d in &designs {
                let file = d.to_string_lossy().into_owned();
                ui.selectable_value(&mut chosen, file, label(d));
            }
        });
    let changed = chosen != before;
    if changed {
        *value = serde_json::Value::String(chosen);
    }
    changed
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("generated-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn the_new_folder_comes_first_and_the_old_one_is_still_read() {
        let docs = Path::new("/home/me/Documents");
        assert_eq!(
            roots_in(docs),
            vec![
                docs.join("PowerWhittle").join("Generated"),
                docs.join("CutCraft").join("Generated"),
            ]
        );
    }

    #[test]
    fn designs_are_found_in_both_folders_without_their_photos() {
        let docs = temp("both");
        let roots = roots_in(&docs);
        let new = roots[0].join("Ornament");
        let old = roots[1].join("Borders");
        std::fs::create_dir_all(&new).unwrap();
        std::fs::create_dir_all(&old).unwrap();
        std::fs::write(new.join("Leaves.png"), b"").unwrap();
        std::fs::write(old.join("Oak.png"), b"").unwrap();
        std::fs::write(old.join("Oak.jpg"), b"").unwrap();
        let found = designs_in(&roots);
        assert_eq!(found.len(), 2, "{found:?}");
        let labels: Vec<_> = found.iter().map(|d| label(d)).collect();
        assert!(
            labels.contains(&"Ornament ▸ Leaves".to_owned()),
            "{labels:?}"
        );
        assert!(labels.contains(&"Borders ▸ Oak".to_owned()), "{labels:?}");
    }

    #[test]
    fn no_folder_means_no_designs() {
        assert_eq!(
            designs_in(&[PathBuf::from("/no/such/folder")]),
            Vec::<PathBuf>::new()
        );
    }
}
