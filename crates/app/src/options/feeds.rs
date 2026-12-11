//! Edit ▸ Options ▸ Feeds and Speeds. The page draws itself
//! ([`powerwhittle_tool_database::feeds_page`]): its numbers are kept in the Materials Library, the
//! Bit Library and Machine Configuration, not here.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// The Feeds and Speeds page's key.
pub const FEEDS: &str = "feeds";

/// Nothing of its own: it gives the page its place in the list.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct Feeds {}
