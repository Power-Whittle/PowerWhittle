//! The person's Google AI key and today's picture allowance, shared by every module that asks
//! for them with `uses = ["google_ai_key"]` in its `module.toml`.
//!
//! The app sets them ([`shared`]): the key from the computer's password store, kept once in
//! Options ▸ Google AI, and how many pictures may still be made today under the daily limit
//! set there. A module tool hands both to its program, refuses before it starts when there is
//! no key or nothing left, and counts what the program says it made
//! ([`crate::protocol::Reply::ai_pictures_made`]) for the app to add to the day's tally
//! ([`AiState::take_made`]).

use std::sync::{Arc, LazyLock, RwLock};

/// The setting a program is handed the key as.
pub const KEY: &str = "google_ai_key";
/// The setting a program is handed today's allowance as: a number, or `null` for no limit.
pub const PICTURES_LEFT: &str = "ai_pictures_left";
/// The settings PowerWhittle hands over itself, which no module may name as its own.
pub const HANDED: [&str; 2] = [KEY, PICTURES_LEFT];

/// What every module that uses the key shares.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct AiState {
    /// The key, once the person has kept one.
    pub key: Option<String>,
    /// How many pictures may still be made today; `None` when there is no daily limit.
    pub pictures_left: Option<u32>,
    /// Pictures made since the app last took the count.
    pub pictures_made: u32,
}

impl AiState {
    /// `made` more pictures: counted, and taken off today's allowance.
    pub fn made(&mut self, made: u32) {
        self.pictures_made = self.pictures_made.saturating_add(made);
        if let Some(left) = &mut self.pictures_left {
            *left = left.saturating_sub(made);
        }
    }

    /// The pictures made since last asked, for the app's tally; the count starts again.
    pub fn take_made(&mut self) -> u32 {
        std::mem::take(&mut self.pictures_made)
    }
}

/// The state, shared by the tools that use it and the app that keeps it current.
pub type AiShare = Arc<RwLock<AiState>>;

/// The one state the app and every loaded module share.
pub fn shared() -> AiShare {
    static SHARED: LazyLock<AiShare> = LazyLock::new(AiShare::default);
    SHARED.clone()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pictures_made_come_off_the_allowance_and_are_counted_once() {
        let mut state = AiState {
            key: Some("k".into()),
            pictures_left: Some(3),
            pictures_made: 0,
        };
        state.made(2);
        assert_eq!(state.pictures_left, Some(1));
        state.made(5);
        assert_eq!(state.pictures_left, Some(0), "never below none left");
        assert_eq!(state.take_made(), 7);
        assert_eq!(state.take_made(), 0, "taken once");
        let mut unlimited = AiState::default();
        unlimited.made(4);
        assert_eq!(unlimited.pictures_left, None);
    }
}
