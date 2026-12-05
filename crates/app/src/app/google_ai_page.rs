//! Options ▸ Google AI, under its daily limit: the one Google AI key every tool that draws
//! with Google shares (Generate Border, and any module that `uses` it), with Save Key, Test
//! Key and Forget Key, and how many pictures have been asked for today and this month. Also
//! the tally kept to that limit, once a frame ([`CutCraftApp::follow_google_ai`]).

use super::CutCraftApp;
use crate::google_ai::{Kept, KeyStore, Tally};
use eframe::egui;
use powerwhittle_bug_report::hint::HoverHint;
use powerwhittle_i18n::tr;
use std::path::PathBuf;
use std::sync::mpsc;

/// The key and the tally, between frames.
#[derive(Default)]
pub(super) struct GoogleAiState {
    /// Where the key is kept (none in tests).
    pub keys: Option<KeyStore>,
    /// Whether a key is kept, once read: never the key itself.
    kept: Option<bool>,
    /// The key being typed in, before Save Key.
    typed: String,
    /// What the last Save Key, Forget Key or Test Key said, and whether it went wrong.
    note: Option<(String, bool)>,
    /// Test Key's answer, while Google is being asked.
    checking: Option<mpsc::Receiver<Result<(), String>>>,
    /// Where the tally is kept (none in tests), and the tally once read.
    pub tally_file: Option<PathBuf>,
    tally: Option<Tally>,
}

impl GoogleAiState {
    /// The key kept, read afresh.
    pub fn key(&self) -> Option<String> {
        self.keys.as_ref().and_then(KeyStore::load)
    }

    /// Whether a key is kept.
    pub fn is_kept(&mut self) -> bool {
        if self.kept.is_none() {
            self.kept = Some(self.key().is_some());
        }
        self.kept == Some(true)
    }

    /// The tally, read from its file the first time.
    pub fn tally(&mut self) -> &mut Tally {
        let file = self.tally_file.clone();
        self.tally
            .get_or_insert_with(|| file.as_deref().map_or_else(Tally::default, Tally::load))
    }

    /// How many more pictures may be asked for today under `limit`; `None` for no limit.
    pub fn left(&mut self, limit: u32) -> Option<u32> {
        self.tally().left(limit, crate::google_ai::today())
    }

    /// `made` more pictures asked for today, counted and kept.
    pub fn add(&mut self, made: u32) -> Result<(), String> {
        let file = self.tally_file.clone();
        let tally = self.tally();
        tally.add(made, crate::google_ai::today());
        file.map_or(Ok(()), |file| tally.save(&file))
    }

    /// The key changed: read again, and handed to the modules that use it.
    fn key_changed(&mut self) {
        self.kept = None;
        crate::google_ai::share_key(self.keys.as_ref());
    }
}

impl CutCraftApp {
    /// Where the key and the tally are kept on this computer, and the key handed to the
    /// modules that use it.
    pub(super) fn load_google_ai(&mut self) {
        self.google_ai.keys = Some(KeyStore::system());
        self.google_ai.tally_file = crate::google_ai::tally_file();
        crate::google_ai::share_key(self.google_ai.keys.as_ref());
    }

    /// Once a frame: the pictures modules asked for join today's tally (kept), and what is
    /// left of today's limit goes back to them.
    pub(super) fn follow_google_ai(&mut self) {
        let limit = self.options.google_ai.daily_limit;
        let file = self.google_ai.tally_file.clone();
        let tally = self.google_ai.tally();
        if crate::google_ai::share_allowance(tally, limit, crate::google_ai::today())
            && let Some(file) = file
            && let Err(e) = tally.save(&file)
        {
            self.status.set_message(&e);
        }
    }

    /// Opens Edit ▸ Options at Google AI.
    pub(super) fn open_google_ai_options(&mut self, ctx: &egui::Context) {
        self.options_editor.open_at(crate::options::GOOGLE_AI);
        ctx.request_repaint();
    }
}

/// Below Options ▸ Google AI's daily limit (`limit`, as edited): the key, and the pictures
/// asked for.
pub(super) fn section(ui: &mut egui::Ui, state: &mut GoogleAiState, limit: u32) {
    ui.separator();
    ui.strong(tr!("google-ai-key-title"));
    ui.label(tr!("google-ai-what-is-sent"));
    if state.keys.is_some() {
        key_box(ui, state);
    }
    ui.hyperlink_to(tr!("google-ai-get-key"), crate::google_ai::KEY_PAGE);
    if let Some(answer) = state.checking.as_ref().map(mpsc::Receiver::try_recv) {
        match answer {
            Ok(answer) => {
                state.checking = None;
                state.note = Some(match answer {
                    Ok(()) => (tr!("google-ai-key-works"), false),
                    Err(e) => (e, true),
                });
            }
            Err(mpsc::TryRecvError::Empty) => {
                ui.horizontal(|ui| {
                    ui.spinner();
                    ui.label(tr!("google-ai-checking"));
                });
                ui.ctx().request_repaint();
            }
            Err(mpsc::TryRecvError::Disconnected) => state.checking = None,
        }
    }
    if let Some((note, wrong)) = &state.note {
        if *wrong {
            ui.colored_label(ui.visuals().error_fg_color, note);
        } else {
            ui.label(note);
        }
    }
    ui.separator();
    let day = crate::google_ai::today();
    let tally = state.tally().clone();
    let today = tally.on(day);
    ui.label(if limit == 0 {
        tr!("google-ai-today-no-limit", made = today)
    } else {
        tr!("google-ai-today", made = today, limit = limit)
    });
    ui.label(tr!("google-ai-this-month", made = tally.in_month_of(day)));
}

/// The key box: Save Key keeps what was typed in the password store; once one is kept, only
/// that it is (never the key itself), with Test Key and Forget Key.
fn key_box(ui: &mut egui::Ui, state: &mut GoogleAiState) {
    let Some(keys) = state.keys.clone() else {
        return;
    };
    if state.is_kept() {
        ui.horizontal(|ui| {
            ui.label(tr!("google-ai-key-kept"));
            if ui
                .add_enabled(
                    state.checking.is_none(),
                    egui::Button::new(tr!("google-ai-test-key")),
                )
                .on_hover_hint(tr!("google-ai-test-key.tooltip"))
                .clicked()
                && let Some(key) = state.key()
            {
                let (send, answer) = mpsc::channel();
                std::thread::spawn(move || {
                    let _ = send.send(crate::google_ai::check_key(&key));
                });
                state.checking = Some(answer);
                state.note = None;
            }
            if ui
                .button(tr!("google-ai-forget-key"))
                .on_hover_hint(tr!("google-ai-forget-key.tooltip"))
                .clicked()
            {
                state.note = keys.forget().err().map(|e| (e, true));
                state.key_changed();
            }
        });
        return;
    }
    ui.horizontal(|ui| {
        ui.label(tr!("google-ai-key"));
        ui.add(
            egui::TextEdit::singleline(&mut state.typed)
                .password(true)
                .desired_width(ui.available_width() * 0.6),
        )
        .on_hover_hint(tr!("google-ai-key.tooltip"));
        let typed = !state.typed.trim().is_empty();
        if ui
            .add_enabled(typed, egui::Button::new(tr!("google-ai-save-key")))
            .on_hover_hint(tr!("google-ai-save-key.tooltip"))
            .clicked()
        {
            let typed = std::mem::take(&mut state.typed);
            state.note = Some(match keys.save(&typed) {
                Ok(Kept::PasswordStore) => (tr!("google-ai-key-saved"), false),
                Ok(Kept::PrivateFile) => (tr!("google-ai-key-saved-file"), false),
                Err(e) => (e, true),
            });
            state.key_changed();
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pictures_asked_for_are_counted_against_the_limit_and_kept() {
        let dir = std::env::temp_dir().join(format!("pw-google-ai-page-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let mut state = GoogleAiState {
            tally_file: Some(dir.join("ai-pictures.json")),
            ..GoogleAiState::default()
        };
        assert_eq!(state.left(25), Some(25));
        state.add(2).unwrap();
        assert_eq!(state.left(25), Some(23));
        assert_eq!(state.left(0), None);
        let again = GoogleAiState {
            tally_file: Some(dir.join("ai-pictures.json")),
            ..GoogleAiState::default()
        }
        .left(25);
        assert_eq!(again, Some(23), "read back from its file");
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn a_kept_key_is_seen_once_saved_and_gone_once_forgotten() {
        let dir = std::env::temp_dir().join(format!("pw-google-ai-key-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let keys = KeyStore::File(dir.join("google-key"));
        let mut state = GoogleAiState {
            keys: Some(keys.clone()),
            ..GoogleAiState::default()
        };
        assert!(!state.is_kept());
        keys.save("abc").unwrap();
        state.key_changed();
        assert!(state.is_kept());
        assert_eq!(state.key().as_deref(), Some("abc"));
        keys.forget().unwrap();
        state.key_changed();
        assert!(!state.is_kept());
        let _ = std::fs::remove_dir_all(dir);
    }
}
