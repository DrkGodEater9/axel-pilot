//! What the person chose: which AI service to use and whether to keep history.

use serde::{Deserialize, Serialize};

/// Which wire format a service speaks.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Api {
    /// `chat/completions`, spoken by most services.
    OpenAi,
    Anthropic,
}

pub struct Provider {
    pub name: &'static str,
    pub url: &'static str,
    pub api: Api,
}

const fn openai(name: &'static str, url: &'static str) -> Provider {
    Provider {
        name,
        url,
        api: Api::OpenAi,
    }
}

pub const PROVIDERS: &[Provider] = &[
    openai("OpenAI (ChatGPT)", "https://api.openai.com/v1"),
    Provider {
        name: "Anthropic (Claude)",
        url: "https://api.anthropic.com/v1",
        api: Api::Anthropic,
    },
    openai(
        "Google (Gemini)",
        "https://generativelanguage.googleapis.com/v1beta/openai",
    ),
    openai("Groq", "https://api.groq.com/openai/v1"),
    openai("OpenRouter", "https://openrouter.ai/api/v1"),
    openai("En este PC (Ollama)", "http://localhost:11434/v1"),
    openai("Otro compatible", ""),
];

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub provider: usize,
    pub url: String,
    pub model: String,
    /// Speech recognition model; empty uses the one on this PC.
    pub voice_model: String,
    /// Never written as is: the platform encrypts it before saving.
    #[serde(skip)]
    pub key: String,
    /// The encrypted key, as text.
    pub sealed_key: String,
    pub keep_history: bool,
    /// Nothing is listened to until the button is pressed.
    pub button_only: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            provider: 0,
            url: PROVIDERS[0].url.to_owned(),
            model: String::new(),
            voice_model: String::new(),
            key: String::new(),
            sealed_key: String::new(),
            keep_history: true,
            button_only: false,
        }
    }
}

impl Settings {
    pub fn provider(&self) -> &'static Provider {
        PROVIDERS.get(self.provider).unwrap_or(&PROVIDERS[0])
    }

    /// Enough to make a request. A model on this PC needs no key.
    pub fn has_ai(&self) -> bool {
        !self.model.is_empty() && self.safe_url() && (!self.key.is_empty() || self.is_local())
    }

    /// Whether the service can also turn speech into text.
    pub fn has_cloud_voice(&self) -> bool {
        self.has_ai() && !self.voice_model.is_empty()
    }

    fn is_local(&self) -> bool {
        ["http://localhost", "http://127.0.0.1"]
            .iter()
            .any(|start| {
                self.url
                    .strip_prefix(start)
                    .is_some_and(|rest| rest.is_empty() || rest.starts_with([':', '/']))
            })
    }

    /// The key must never travel unencrypted over a network.
    pub fn safe_url(&self) -> bool {
        self.url.starts_with("https://") || self.is_local()
    }

    pub fn from_text(text: &str) -> Self {
        toml::from_str(text).unwrap_or_default()
    }

    pub fn to_text(&self) -> String {
        toml::to_string(self).unwrap_or_default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_plain_key_is_never_written() {
        let settings = Settings {
            key: "secreto".into(),
            sealed_key: "abc".into(),
            ..Settings::default()
        };
        let text = settings.to_text();
        assert!(!text.contains("secreto"));
        assert_eq!(Settings::from_text(&text).sealed_key, "abc");
    }

    #[test]
    fn keys_only_travel_encrypted() {
        let mut s = Settings {
            key: "k".into(),
            model: "m".into(),
            ..Settings::default()
        };
        assert!(s.has_ai());
        for url in ["http://example.com", "http://localhost.example.com", ""] {
            s.url = url.into();
            assert!(!s.has_ai(), "{url}");
        }
        s.url = "http://localhost:11434/v1".into();
        s.key.clear();
        assert!(s.has_ai());
    }
}
