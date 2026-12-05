//! Options ▸ Library: how the Library keeps what it knows about your files.

use super::{Deserialize, JsonSchema, Serialize};

/// The Library tab: its index of your files.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[allow(
    clippy::struct_excessive_bools,
    reason = "each is one tick in Options ▸ Library"
)]
pub struct LibrarySettings {
    /// Where the Library keeps what it knows about each file (its tags), by the file's
    /// contents, so a file renamed, moved, or on a share mounted somewhere else keeps them.
    /// Kept in each library folder, computers that share a network folder share its tags and
    /// previews too
    #[serde(default)]
    #[schemars(title = "Keep the Library index")]
    pub index: IndexPlace,
    /// Shows a design's variants (files named alike but for an ending such as _2 or
    /// _original) as one tile with a count on it; click the count to show them all
    #[serde(default = "yes")]
    #[schemars(title = "Group variants")]
    pub group_variants: bool,
    /// Suggests tags from each file's name and the folders it is in ("0330. Bull.stl" in
    /// Animals suggests bull and animals). Suggestions are searched at once, and shown
    /// fainter than your own tags until you keep them
    #[serde(default = "yes")]
    #[schemars(title = "Suggest tags from names and folders")]
    pub suggest_tags: bool,
    /// Keeps suggested tags as tags as each file is first seen, without asking
    #[serde(default)]
    #[schemars(title = "Accept suggested tags automatically")]
    pub accept_suggestions: bool,
    /// With the ADV-Lib and Tag add-on installed: looks at each file's picture once, in the
    /// background, and suggests tags for what it shows (eagle, snowman, lettering). Off, no
    /// pictures are looked at, and search by meaning uses only those already looked at
    #[serde(default = "yes")]
    #[schemars(title = "Suggest tags from pictures")]
    pub tag_pictures: bool,
}

impl Default for LibrarySettings {
    fn default() -> Self {
        Self {
            index: IndexPlace::default(),
            group_variants: true,
            suggest_tags: true,
            accept_suggestions: false,
            tag_pictures: true,
        }
    }
}

fn yes() -> bool {
    true
}

impl LibrarySettings {
    /// Hands the setting to the Library.
    pub fn apply(&self) {
        crate::clipart::index::set_place(self.index);
        crate::clipart::set_grouped(self.group_variants);
        crate::clipart::set_suggestions(self.suggest_tags, self.accept_suggestions);
        crate::clipart::set_from_pictures(self.tag_pictures);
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
