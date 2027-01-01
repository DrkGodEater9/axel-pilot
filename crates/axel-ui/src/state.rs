//! Which screen is showing and what each click or key does. No platform code.

use axel_core::history::Entry;
use axel_core::settings::{Settings, PROVIDERS};

use crate::canvas::{Canvas, Font};
use crate::screens::{self, CardView, SettingsView, PER_PAGE};

const LONGEST_COMMAND: usize = 80;
const LONGEST_FIELD: usize = 300;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Field {
    Key,
    Model,
    Url,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Screen {
    #[default]
    Home,
    Settings,
    History,
}

/// Something only the platform can do.
#[derive(Debug, PartialEq, Eq)]
pub enum Effect {
    None,
    Close,
    /// The person wants to speak without saying the name.
    Talk,
    Submit(String),
    OpenSettings,
    OpenHistory,
    ClearHistory,
    /// Try the settings and keep them if they work.
    Save(Settings),
}

#[derive(Default)]
pub struct State {
    pub screen: Screen,
    pub said: String,
    pub heard: String,
    pub listening: bool,
    typed: String,
    form: Settings,
    focus: Option<Field>,
    /// The key in the form came from disk, so it belongs to the saved address.
    saved_key: bool,
    models: Vec<String>,
    pub status: String,
    entries: Vec<Entry>,
    page: usize,
    confirming: bool,
}

impl State {
    pub fn show_settings(&mut self, saved: Settings) {
        self.saved_key = !saved.key.is_empty();
        self.form = saved;
        self.focus = None;
        self.status.clear();
        self.screen = Screen::Settings;
    }

    pub fn show_history(&mut self, entries: Vec<Entry>) {
        self.entries = entries;
        self.page = 0;
        self.confirming = false;
        self.screen = Screen::History;
    }

    /// The result of trying the settings.
    pub fn checked(&mut self, result: Result<(Settings, Vec<String>), String>) {
        match result {
            Ok((settings, models)) => {
                self.saved_key = !settings.key.is_empty();
                self.status = if settings.has_cloud_voice() {
                    format!("¡Listo! Pienso con {} y oigo con IA.", settings.model)
                } else if settings.has_ai() {
                    format!("Conectado con {}. Oigo con la voz del PC.", settings.model)
                } else {
                    "Guardado, sin inteligencia artificial.".into()
                };
                self.form = settings;
                self.models = models;
            }
            Err(reason) => self.status = reason,
        }
    }

    pub fn draw(&self, c: &mut Canvas, font: &Font) {
        match self.screen {
            Screen::Home => screens::card(
                c,
                font,
                &CardView {
                    said: &self.said,
                    heard: &self.heard,
                    listening: self.listening,
                    typed: &self.typed,
                },
            ),
            Screen::Settings => screens::settings(
                c,
                font,
                &SettingsView {
                    form: &self.form,
                    focus: self.focus,
                    status: &self.status,
                },
            ),
            Screen::History => screens::history(c, font, &self.entries, self.page, self.confirming),
        }
    }

    /// Whether there is something to press at that point; elsewhere drags the card.
    pub fn is_button(&self, x: f32, y: f32) -> bool {
        match self.screen {
            Screen::Home => [
                screens::card_close(),
                screens::card_history(),
                screens::card_settings(),
                screens::card_talk(),
            ]
            .iter()
            .any(|a| a.contains(x, y)),
            Screen::Settings | Screen::History => screens::back().contains(x, y),
        }
    }

    pub fn click(&mut self, x: f32, y: f32) -> Effect {
        let on = |area: crate::canvas::Area| area.contains(x, y);
        match self.screen {
            Screen::Home if on(screens::card_close()) => return Effect::Close,
            Screen::Home if on(screens::card_talk()) => return Effect::Talk,
            Screen::Home if on(screens::card_settings()) => return Effect::OpenSettings,
            Screen::Home if on(screens::card_history()) => return Effect::OpenHistory,
            Screen::Home => {}
            _ if on(screens::back()) => {
                self.screen = Screen::Home;
                self.form = Settings::default();
            }
            Screen::Settings => return self.click_settings(x, y),
            Screen::History => {
                let pages = self.entries.len().div_ceil(PER_PAGE);
                if on(screens::clear()) {
                    if self.confirming {
                        self.entries.clear();
                        self.page = 0;
                        self.confirming = false;
                        return Effect::ClearHistory;
                    }
                    self.confirming = true;
                    return Effect::None;
                }
                self.confirming = false;
                if on(screens::older()) && self.page + 1 < pages {
                    self.page += 1;
                } else if on(screens::newer()) {
                    self.page = self.page.saturating_sub(1);
                }
            }
        }
        Effect::None
    }

    fn click_settings(&mut self, x: f32, y: f32) -> Effect {
        let on = |area: crate::canvas::Area| area.contains(x, y);
        self.focus = [Field::Key, Field::Model, Field::Url]
            .into_iter()
            .find(|&f| on(screens::field(f)));
        if on(screens::provider_previous()) {
            self.choose(self.form.provider + PROVIDERS.len() - 1);
        } else if on(screens::provider_next()) {
            self.choose(self.form.provider + 1);
        } else if on(screens::model_previous()) {
            self.other_model(false);
        } else if on(screens::model_next()) {
            self.other_model(true);
        } else if on(screens::keep_history()) {
            self.form.keep_history = !self.form.keep_history;
            self.status = "Pulse Probar y guardar para aplicarlo.".into();
        } else if on(screens::listen_mode()) {
            self.form.button_only = !self.form.button_only;
            self.status = "Pulse Probar y guardar para aplicarlo.".into();
        } else if on(screens::save()) {
            self.status = "Probando la conexión...".into();
            return Effect::Save(self.form.clone());
        }
        Effect::None
    }

    fn choose(&mut self, provider: usize) {
        self.form.provider = provider % PROVIDERS.len();
        self.form.url = self.form.provider().url.to_owned();
        // A key and a model belong to one service: never send them to another.
        self.form.key.clear();
        self.form.model.clear();
        self.form.voice_model.clear();
        self.models.clear();
        self.status.clear();
    }

    fn other_model(&mut self, forward: bool) {
        let count = self.models.len();
        if count == 0 {
            self.status = "Pulse primero Probar y guardar para ver los modelos.".into();
            return;
        }
        let now = self.models.iter().position(|m| *m == self.form.model);
        let next = match now {
            Some(i) if forward => (i + 1) % count,
            Some(i) => (i + count - 1) % count,
            None => 0,
        };
        self.form.model.clone_from(&self.models[next]);
        self.status = "Pulse Probar y guardar para usar este modelo.".into();
    }

    fn focused(&mut self) -> Option<&mut String> {
        let focus = self.focus?;
        if focus == Field::Url && self.saved_key {
            // The saved key must not follow a new address.
            self.form.key.clear();
            self.saved_key = false;
        }
        if focus == Field::Key && self.saved_key {
            self.form.key.clear();
            self.saved_key = false;
        }
        Some(match focus {
            Field::Key => &mut self.form.key,
            Field::Model => &mut self.form.model,
            Field::Url => &mut self.form.url,
        })
    }

    /// A character from the keyboard, including Enter, Backspace and Tab.
    pub fn key(&mut self, c: char) -> Effect {
        match (self.screen, c) {
            (Screen::Home, '\r') => {
                let text = std::mem::take(&mut self.typed);
                if !text.trim().is_empty() {
                    return Effect::Submit(text);
                }
            }
            (Screen::Home, '\u{8}') => {
                self.typed.pop();
            }
            (Screen::Settings, '\t') => {
                self.focus = Some(match self.focus {
                    Some(Field::Key) => Field::Model,
                    Some(Field::Model) => Field::Url,
                    _ => Field::Key,
                });
            }
            (Screen::Settings, '\r') => return self.click_settings_save(),
            (Screen::Settings, '\u{8}') => {
                if let Some(value) = self.focused() {
                    value.pop();
                }
            }
            (_, c) if !c.is_control() => self.paste(&c.to_string()),
            _ => {}
        }
        Effect::None
    }

    fn click_settings_save(&mut self) -> Effect {
        let save = screens::save();
        self.click_settings(save.x + 1.0, save.y + 1.0)
    }

    pub fn paste(&mut self, text: &str) {
        let clean = text.chars().filter(|c| !c.is_control());
        match self.screen {
            Screen::Home => {
                let room = LONGEST_COMMAND.saturating_sub(self.typed.chars().count());
                self.typed.extend(clean.take(room));
            }
            Screen::Settings => {
                if let Some(value) = self.focused() {
                    let room = LONGEST_FIELD.saturating_sub(value.chars().count());
                    value.extend(clean.take(room).filter(|c| !c.is_whitespace()));
                }
            }
            Screen::History => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::canvas::Area;

    fn click(state: &mut State, a: Area) -> Effect {
        state.click(a.x + a.w / 2.0, a.y + a.h / 2.0)
    }

    fn saved() -> Settings {
        Settings {
            key: "old-key".into(),
            model: "m".into(),
            ..Settings::default()
        }
    }

    #[test]
    fn typing_and_enter_send_a_command() {
        let mut s = State::default();
        for c in "abre word".chars() {
            s.key(c);
        }
        assert_eq!(s.key('\r'), Effect::Submit("abre word".into()));
    }

    #[test]
    fn a_saved_key_never_reaches_another_address() {
        let mut s = State::default();
        s.show_settings(saved());
        click(&mut s, screens::field(Field::Url));
        s.key('x');
        assert!(s.form.key.is_empty());

        s.show_settings(saved());
        click(&mut s, screens::provider_next());
        assert!(s.form.key.is_empty() && s.form.model.is_empty());
    }

    #[test]
    fn pasting_replaces_the_saved_key() {
        let mut s = State::default();
        s.show_settings(saved());
        click(&mut s, screens::field(Field::Key));
        s.paste(" new-key\r\n");
        assert_eq!(s.form.key, "new-key");
        assert!(matches!(click(&mut s, screens::save()), Effect::Save(f) if f.key == "new-key"));
    }

    #[test]
    fn clearing_history_asks_twice() {
        let mut s = State::default();
        s.show_history(vec![Entry {
            axel: true,
            text: "hola".into(),
        }]);
        assert_eq!(click(&mut s, screens::clear()), Effect::None);
        assert_eq!(click(&mut s, screens::clear()), Effect::ClearHistory);
    }
}
