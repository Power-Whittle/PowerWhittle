//! Options ▸ Library: how the Library keeps what it knows about your files.

use super::{Deserialize, JsonSchema, Serialize};

/// The Library tab: its index of your files.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct LibrarySettings {
    /// Where the Library keeps what it knows about each file (its tags), by the file's
    /// contents, so a file renamed, moved, or on a share mounted somewhere else keeps them.
    /// Kept in each library folder, computers that share a network folder share its tags too
    #[serde(default)]
    #[schemars(title = "Keep the Library index")]
    pub index: IndexPlace,
}

impl LibrarySettings {
    /// Hands the setting to the Library.
    pub fn apply(&self) {
        crate::clipart::index::set_place(self.index);
    }
}

/// Where the Library's index is kept.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum IndexPlace {
    /// Each computer keeps its own, and nothing is written beside your files
    #[default]
    #[schemars(title = "In PowerWhittle's settings folder")]
    Settings,
    /// In a hidden .powerwhittle-library folder in each library folder, one file per
    /// computer. A folder that can't be written to keeps its part in the settings folder
    #[schemars(title = "In each library folder (shared between computers)")]
    Folders,
}
