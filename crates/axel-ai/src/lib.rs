//! HTTP side of the AI: the two request formats almost every service speaks.

use std::sync::OnceLock;
use std::time::Duration;

use axel_core::brain::{Turn, Who};
use axel_core::hearing;
use axel_core::ports::Model;
use axel_core::settings::{Api, Settings};
use serde_json::{json, Value};

const PATIENCE: Duration = Duration::from_secs(45);
/// A sentence is short; past this the PC understands it by itself.
const HEARING_PATIENCE: Duration = Duration::from_secs(12);
const LONGEST_REPLY: u32 = 1024;

/// Shared, so a connection is reused instead of opened for every sentence.
fn agent() -> ureq::Agent {
    static AGENT: OnceLock<ureq::Agent> = OnceLock::new();
    AGENT
        .get_or_init(|| {
            let config = ureq::Agent::config_builder().timeout_global(Some(PATIENCE));
            #[cfg(windows)]
            let config = config.tls_config(
                ureq::tls::TlsConfig::builder()
                    .provider(ureq::tls::TlsProvider::NativeTls)
                    .root_certs(ureq::tls::RootCerts::PlatformVerifier)
                    .build(),
            );
            config.build().new_agent()
        })
        .clone()
}

pub struct Client {
    settings: Settings,
}

impl Client {
    pub fn new(settings: Settings) -> Self {
        Self { settings }
    }
}

impl Model for Client {
    fn ready(&self) -> bool {
        self.settings.has_ai()
    }

    fn complete(&mut self, system: &str, turns: &[Turn]) -> Result<String, String> {
        complete(&self.settings, system, turns)
    }
}

/// Checks the settings by really asking something, choosing a model if the
/// person did not. Returns the settings to keep and the models on offer.
pub fn check(mut settings: Settings) -> Result<(Settings, Vec<String>), String> {
    if !settings.safe_url() {
        return Err("La dirección debe empezar por https://".into());
    }
    let listed = models(&settings);
    if settings.model.is_empty() {
        let chat: Vec<String> = listed
            .clone()?
            .into_iter()
            .filter(|id| is_chat(id))
            .collect();
        settings.model = pick(&chat).ok_or("El servicio no ofrece ningún modelo")?;
    }
    complete(
        &settings,
        "Responde solo: listo",
        &[Turn::person("¿Estás?")],
    )?;
    let all = listed.unwrap_or_default();
    settings.voice_model = pick_voice(&all).unwrap_or_default();
    Ok((settings, all.into_iter().filter(|id| is_chat(id)).collect()))
}

/// Turns a recorded sentence (WAV) into text with the person's service.
pub fn transcribe(settings: &Settings, wav: &[u8]) -> Result<Option<String>, String> {
    const EDGE: &str = "axel-audio-boundary";
    let mut body = Vec::with_capacity(wav.len() + 512);
    for (name, value) in [
        ("model", settings.voice_model.as_str()),
        ("language", "es"),
        ("response_format", "json"),
    ] {
        let part = format!(
            "--{EDGE}\r\ncontent-disposition: form-data; name=\"{name}\"\r\n\r\n{value}\r\n"
        );
        body.extend_from_slice(part.as_bytes());
    }
    let head = format!(
        "--{EDGE}\r\ncontent-disposition: form-data; name=\"file\"; filename=\"voz.wav\"\r\n\
         content-type: audio/wav\r\n\r\n"
    );
    body.extend_from_slice(head.as_bytes());
    body.extend_from_slice(wav);
    body.extend_from_slice(format!("\r\n--{EDGE}--\r\n").as_bytes());

    let url = format!(
        "{}/audio/transcriptions",
        settings.url.trim_end_matches('/')
    );
    let mut request = agent()
        .post(&url)
        .config()
        .timeout_global(Some(HEARING_PATIENCE))
        .build()
        .header(
            "content-type",
            &format!("multipart/form-data; boundary={EDGE}"),
        );
    for (name, value) in headers(settings) {
        request = request.header(name, &value);
    }
    let reply: Value = request
        .send(&body[..])
        .and_then(|mut r| r.body_mut().read_json())
        .map_err(explain)?;
    let text = reply["text"]
        .as_str()
        .ok_or("El servicio respondió algo que no entiendo")?;
    Ok(hearing::clean(text))
}

/// Every model the service offers.
pub fn models(settings: &Settings) -> Result<Vec<String>, String> {
    let url = format!("{}/models", settings.url.trim_end_matches('/'));
    let mut request = agent().get(&url);
    for (name, value) in headers(settings) {
        request = request.header(name, &value);
    }
    let reply: Value = request
        .call()
        .and_then(|mut r| r.body_mut().read_json())
        .map_err(explain)?;
    let mut names: Vec<String> = reply["data"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|m| m["id"].as_str())
        .map(|id| id.strip_prefix("models/").unwrap_or(id).to_owned())
        .collect();
    names.sort();
    names.dedup();
    Ok(names)
}

fn is_chat(id: &str) -> bool {
    let id = id.to_lowercase();
    ![
        "embed",
        "whisper",
        "tts",
        "audio",
        "image",
        "dall",
        "moderation",
        "realtime",
        "transcribe",
        "guard",
        "sora",
        "veo",
        "imagen",
    ]
    .iter()
    .any(|other| id.contains(other))
}

fn pick_voice(models: &[String]) -> Option<String> {
    [
        "whisper-large-v3-turbo",
        "gpt-transcribe",
        "whisper",
        "transcribe",
    ]
    .iter()
    .find_map(|wanted| {
        models.iter().find(|m| {
            m.contains(wanted)
                && !["diarize", "live", "realtime"]
                    .iter()
                    .any(|k| m.contains(k))
        })
    })
    .cloned()
}

/// A small, cheap model is enough for short instructions.
fn pick(models: &[String]) -> Option<String> {
    ["flash-lite", "haiku", "mini", "flash", "instant", "small"]
        .iter()
        .find_map(|size| models.iter().rev().find(|m| m.contains(size)))
        .or_else(|| models.first())
        .cloned()
}

fn headers(settings: &Settings) -> Vec<(&'static str, String)> {
    let key = settings.key.trim();
    match settings.provider().api {
        Api::Anthropic => vec![
            ("x-api-key", key.to_owned()),
            ("anthropic-version", "2023-06-01".to_owned()),
        ],
        Api::OpenAi if key.is_empty() => Vec::new(),
        Api::OpenAi => vec![("authorization", format!("Bearer {key}"))],
    }
}

fn complete(settings: &Settings, system: &str, turns: &[Turn]) -> Result<String, String> {
    let base = settings.url.trim_end_matches('/');
    let mut messages: Vec<Value> = Vec::new();
    for turn in turns {
        let role = match turn.who {
            Who::Person => "user",
            Who::Axel => "assistant",
        };
        // Some services want the roles to alternate, starting with the person.
        match messages.last_mut() {
            Some(last) if last["role"] == role => {
                let joined = format!("{}\n{}", last["content"].as_str().unwrap_or(""), turn.text);
                last["content"] = Value::String(joined);
            }
            None if role == "assistant" => {}
            _ => messages.push(json!({"role": role, "content": turn.text})),
        }
    }
    let (url, body) = match settings.provider().api {
        Api::Anthropic => (
            format!("{base}/messages"),
            json!({"model": settings.model, "max_tokens": LONGEST_REPLY,
                   "system": system, "messages": messages}),
        ),
        Api::OpenAi => {
            messages.insert(0, json!({"role": "system", "content": system}));
            (
                format!("{base}/chat/completions"),
                json!({"model": settings.model, "messages": messages}),
            )
        }
    };
    let mut request = agent().post(&url);
    for (name, value) in headers(settings) {
        request = request.header(name, &value);
    }
    let reply: Value = request
        .send_json(&body)
        .and_then(|mut r| r.body_mut().read_json())
        .map_err(explain)?;
    let text = match settings.provider().api {
        Api::Anthropic => reply["content"]
            .as_array()
            .into_iter()
            .flatten()
            .find_map(|part| part["text"].as_str()),
        Api::OpenAi => reply["choices"][0]["message"]["content"].as_str(),
    };
    text.map(str::to_owned)
        .ok_or_else(|| "El servicio respondió algo que no entiendo".into())
}

fn explain(error: ureq::Error) -> String {
    match error {
        ureq::Error::StatusCode(401 | 403) => "La clave no sirve para este servicio".into(),
        ureq::Error::StatusCode(404) => "No existe ese modelo o esa dirección".into(),
        ureq::Error::StatusCode(429) => "Se acabó el saldo o el cupo de la clave".into(),
        ureq::Error::StatusCode(code) => format!("El servicio respondió con el error {code}"),
        _ => "No pude conectarme. Revise el internet y la dirección".into(),
    }
}

#[cfg(test)]
mod tests {
    use std::io::{Read, Write};
    use std::net::TcpListener;
    use std::thread;

    use super::*;

    /// Answers one request per reply and returns what was received.
    fn server(replies: Vec<&'static str>) -> (Settings, thread::JoinHandle<Vec<String>>) {
        let listener = TcpListener::bind("127.0.0.1:0").expect("free port");
        let url = format!(
            "http://127.0.0.1:{}/v1",
            listener.local_addr().expect("bound").port()
        );
        let served = thread::spawn(move || {
            replies
                .into_iter()
                .map(|body| {
                    let (mut socket, _) = listener.accept().expect("request");
                    let mut seen = Vec::new();
                    let mut part = [0u8; 4096];
                    loop {
                        let n = socket.read(&mut part).expect("readable");
                        seen.extend_from_slice(&part[..n]);
                        let text = String::from_utf8_lossy(&seen).into_owned();
                        let Some((head, sent)) = text.split_once("\r\n\r\n") else {
                            continue;
                        };
                        let wanted: usize = head
                            .to_lowercase()
                            .split("content-length: ")
                            .nth(1)
                            .and_then(|v| v.split("\r\n").next()?.parse().ok())
                            .unwrap_or(0);
                        if n == 0 || sent.len() >= wanted {
                            break;
                        }
                    }
                    let _ = write!(
                        socket,
                        "HTTP/1.1 200 OK\r\ncontent-type: application/json\r\n\
                         content-length: {}\r\nconnection: close\r\n\r\n{body}",
                        body.len()
                    );
                    String::from_utf8_lossy(&seen).into_owned()
                })
                .collect()
        });
        let settings = Settings {
            url,
            key: "k-123".into(),
            ..Settings::default()
        };
        (settings, served)
    }

    #[test]
    fn checking_picks_a_small_model_and_sends_the_key() {
        let (settings, served) = server(vec![
            r#"{"data":[{"id":"big-1"},{"id":"small-mini"},{"id":"text-embedding"},{"id":"whisper-large-v3-turbo"}]}"#,
            r#"{"choices":[{"message":{"content":"listo"}}]}"#,
        ]);
        let (kept, offered) = check(settings).expect("works");
        assert_eq!(kept.model, "small-mini");
        assert_eq!(kept.voice_model, "whisper-large-v3-turbo");
        assert_eq!(offered, ["big-1", "small-mini"]);
        let requests = served.join().expect("served");
        assert!(requests[1].starts_with("POST /v1/chat/completions"));
        assert!(requests[1]
            .to_lowercase()
            .contains("authorization: bearer k-123"));
    }

    #[test]
    fn a_recording_is_sent_and_its_text_returned() {
        let (mut settings, served) = server(vec![r#"{"text":" Abre Word. "}"#]);
        settings.voice_model = "w".into();
        let text = transcribe(&settings, b"RIFFdata");
        assert_eq!(text, Ok(Some("Abre Word".into())));
        let request = served.join().expect("served").remove(0);
        assert!(request.starts_with("POST /v1/audio/transcriptions"));
        assert!(request.contains("filename=\"voz.wav\""));
    }

    #[test]
    fn claude_uses_its_own_format() {
        let (mut settings, served) = server(vec![r#"{"content":[{"type":"text","text":"hola"}]}"#]);
        settings.provider = 1;
        settings.model = "m".into();
        let turns = [
            Turn::axel("antes"),
            Turn::person("uno"),
            Turn::person("dos"),
        ];
        let reply = complete(&settings, "reglas", &turns);
        assert_eq!(reply.as_deref(), Ok("hola"));
        let request = served.join().expect("served").remove(0);
        assert!(request.starts_with("POST /v1/messages"));
        assert!(request.contains("x-api-key: k-123"));
        assert!(request.contains(r#""uno\ndos""#), "{request}");
        assert!(!request.contains("antes"));
    }
}
