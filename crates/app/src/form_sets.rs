//! A tool form's saved settings, kept inside PowerWhittle (never a file the user picks):
//! named sets to pick from a drop-down on the form's Defaults tab, and the one set a new form
//! opens with (Set as Default). They live in the settings folder's `templates` folder, which
//! Backup & Restore keeps with the user's templates.
//!
//! - `templates/form-settings/<form id>/<name>.ccsettings`: a named set
//! - `templates/form-defaults/<form id>.ccsettings`: what a new form opens with
//!
//! A settings file saved with the old Save Settings… button straight into `templates` shows
//! in the drop-down of the form it is for, as it is.

use crate::files::{FORM_SETTINGS_EXTENSION, form_settings, load_form_settings};
use serde_json::Value;
use std::path::{Path, PathBuf};

/// The settings never kept in a set or a default: each toolpath gets a name of its own.
const NOT_KEPT: [&str; 1] = ["name"];

/// A saved set: its name, and the file holding it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Saved {
    pub name: String,
    pub path: PathBuf,
}

/// Where form `id`'s named sets are kept, in `templates`.
fn sets_dir(templates: &Path, id: &str) -> PathBuf {
    templates.join("form-settings").join(id)
}

/// Where form `id`'s default is kept, in `templates`.
fn default_file(templates: &Path, id: &str) -> PathBuf {
    templates
        .join("form-defaults")
        .join(format!("{id}.{FORM_SETTINGS_EXTENSION}"))
}

/// The settings folder's `templates` folder, where sets and defaults are kept. A test has
/// none unless it gives one ([`use_folder`]), so no test reads the computer's own.
pub fn templates() -> Option<PathBuf> {
    #[cfg(test)]
    return FOLDER.with(|f| f.borrow().clone());
    #[cfg(not(test))]
    crate::files::config_dir().map(|d| d.join("templates"))
}

#[cfg(test)]
thread_local! {
    static FOLDER: std::cell::RefCell<Option<PathBuf>> = const { std::cell::RefCell::new(None) };
}

/// A test's own `templates` folder, for [`templates`] to give.
#[cfg(test)]
pub fn use_folder(dir: &Path) {
    FOLDER.with(|f| *f.borrow_mut() = Some(dir.to_path_buf()));
}

/// Whether `name` can name a set: some words, none a folder could take apart.
pub fn usable_name(name: &str) -> bool {
    let name = name.trim();
    !name.is_empty()
        && !name.starts_with('.')
        && !name.chars().any(|c| {
            matches!(c, '/' | '\\' | ':' | '*' | '?' | '"' | '<' | '>' | '|') || c.is_control()
        })
}

/// Form `id`'s saved sets, by name: its own, then any saved with the old Save Settings…
/// straight into `templates` for it.
pub fn list(templates: &Path, id: &str) -> Vec<Saved> {
    let mut sets = in_dir(&sets_dir(templates, id), |_| true);
    let older = in_dir(templates, |bytes| {
        serde_json::from_slice::<Value>(bytes).is_ok_and(|v| v["form"] == id)
    });
    sets.extend(older);
    sets.sort_by_key(|s| s.name.to_lowercase());
    sets
}

/// The settings files in `dir` whose bytes `keep` says yes to, named for their files.
fn in_dir(dir: &Path, keep: impl Fn(&[u8]) -> bool) -> Vec<Saved> {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return vec![];
    };
    entries
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|x| x == FORM_SETTINGS_EXTENSION))
        .filter(|p| std::fs::read(p).is_ok_and(|b| keep(&b)))
        .filter_map(|path| {
            let name = path.file_stem()?.to_string_lossy().into_owned();
            Some(Saved { name, path })
        })
        .collect()
}

/// `params` without the settings no set keeps ([`NOT_KEPT`]).
fn kept(params: &Value) -> Value {
    let mut params = params.clone();
    if let Some(map) = params.as_object_mut() {
        for key in NOT_KEPT {
            map.remove(key);
        }
    }
    params
}

/// Saves form `id`'s `params` as the set `name`, over one of that name.
pub fn save(
    templates: &Path,
    id: &str,
    label: &str,
    name: &str,
    params: &Value,
) -> Result<Saved, String> {
    if !usable_name(name) {
        return Err(format!("\"{name}\" can't name saved settings"));
    }
    let dir = sets_dir(templates, id);
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let path = dir.join(format!("{}.{FORM_SETTINGS_EXTENSION}", name.trim()));
    powerwhittle_core::file::write_atomic(&path, &form_settings(id, label, &kept(params)))
        .map_err(|e| e.to_string())?;
    Ok(Saved {
        name: name.trim().to_owned(),
        path,
    })
}

/// Fills `params` from the saved set `set`, keeping the settings no set holds.
pub fn load(set: &Saved, id: &str, label: &str, params: &mut Value) -> Result<(), String> {
    let bytes = std::fs::read(&set.path).map_err(|e| e.to_string())?;
    let mut loaded = params.clone();
    load_form_settings(id, label, &mut loaded, &bytes)?;
    for key in NOT_KEPT {
        loaded[key] = params[key].clone();
    }
    *params = loaded;
    Ok(())
}

/// Gives the set `set` the name `name`, in its own folder.
pub fn rename(set: &Saved, name: &str) -> Result<Saved, String> {
    if !usable_name(name) {
        return Err(format!("\"{name}\" can't name saved settings"));
    }
    let path = set
        .path
        .with_file_name(format!("{}.{FORM_SETTINGS_EXTENSION}", name.trim()));
    if path.exists() {
        return Err(format!(
            "there are saved settings called \"{}\" already",
            name.trim()
        ));
    }
    std::fs::rename(&set.path, &path).map_err(|e| e.to_string())?;
    Ok(Saved {
        name: name.trim().to_owned(),
        path,
    })
}

/// Deletes the set `set`.
pub fn delete(set: &Saved) -> Result<(), String> {
    std::fs::remove_file(&set.path).map_err(|e| e.to_string())
}

/// Makes `params` what a new form `id` opens with.
pub fn set_default(templates: &Path, id: &str, label: &str, params: &Value) -> Result<(), String> {
    let path = default_file(templates, id);
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    }
    powerwhittle_core::file::write_atomic(&path, &form_settings(id, label, &kept(params)))
        .map_err(|e| e.to_string())
}

/// Whether form `id` has a default of the user's.
pub fn has_default(templates: &Path, id: &str) -> bool {
    default_file(templates, id).is_file()
}

/// Every form (by id) with saved settings or a default of the user's, in one look through
/// `templates`: for switching on the drawing tools that had some before their saved settings
/// were hidden ([`crate::options::Yagni::first_look`]).
pub fn saved_forms(templates: &Path) -> std::collections::BTreeSet<String> {
    let mut found = std::collections::BTreeSet::new();
    if let Ok(dirs) = std::fs::read_dir(templates.join("form-settings")) {
        for dir in dirs.flatten().map(|e| e.path()) {
            if !in_dir(&dir, |_| true).is_empty()
                && let Some(id) = dir.file_name()
            {
                found.insert(id.to_string_lossy().into_owned());
            }
        }
    }
    for saved in in_dir(&templates.join("form-defaults"), |_| true) {
        found.insert(saved.name);
    }
    // saved with the old Save Settings… straight into templates: the form is inside
    for saved in in_dir(templates, |_| true) {
        let form = std::fs::read(&saved.path)
            .ok()
            .and_then(|b| serde_json::from_slice::<Value>(&b).ok())
            .and_then(|v| v["form"].as_str().map(str::to_owned));
        found.extend(form);
    }
    found
}

/// What a new form `id` opens with: `built_in` (PowerWhittle's own) with the user's default
/// laid over it, when there is one that still reads.
pub fn opened_with(templates: &Path, id: &str, label: &str, built_in: &Value) -> Value {
    let mut params = built_in.clone();
    if let Ok(bytes) = std::fs::read(default_file(templates, id)) {
        let mut over = params.clone();
        if load_form_settings(id, label, &mut over, &bytes).is_ok() {
            for key in NOT_KEPT {
                over[key] = params[key].clone();
            }
            params = over;
        }
    }
    params
}

#[cfg(test)]
mod tests;
