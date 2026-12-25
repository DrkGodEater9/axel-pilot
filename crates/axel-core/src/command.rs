//! Turns a sentence in Spanish into a [`Command`]. No AI involved.

use crate::catalog::{self, App};
use crate::text::normalize;

#[derive(Debug, PartialEq, Eq)]
pub enum Command {
    /// Do it for me.
    Open(&'static App),
    /// Teach me to open it.
    Teach(&'static App),
    Search(String),
    /// Highlight a button by name.
    Show(String),
    /// A written lesson, asked for by one of its phrases.
    Lesson(String),
    Repeat,
    Help,
    Quit,
    Unknown,
}

const TEACH: &[&str] = &[
    "quiero abrir",
    "enseñame a abrir",
    "como abro",
    "como se abre",
];
const OPEN: &[&str] = &["abreme", "abrir", "abre"];
const SEARCH: &[&str] = &["buscame", "buscar", "busca"];
const SHOW: &[&str] = &["señala", "muestrame", "donde esta"];
const LESSON: &[&str] = &["enseñame a", "como hago para", "quiero"];

pub fn parse(input: &str) -> Command {
    let clean = input.trim().trim_matches(|c| "¿?¡!.,".contains(c)).trim();
    match normalize(clean).as_str() {
        "salir" | "adios" => return Command::Quit,
        "repite" | "repitame" | "otra vez" => return Command::Repeat,
        "ayuda" => return Command::Help,
        _ => {}
    }
    // Order matters: "quiero abrir" must win over "quiero".
    if let Some(app) = after(clean, TEACH).and_then(|rest| catalog::find(&rest)) {
        return Command::Teach(app);
    }
    if let Some(app) = after(clean, OPEN).and_then(|rest| catalog::find(&rest)) {
        return Command::Open(app);
    }
    if let Some(query) = after(clean, SEARCH) {
        return Command::Search(query);
    }
    if let Some(name) = after(clean, SHOW) {
        return Command::Show(name);
    }
    if let Some(phrase) = after(clean, LESSON) {
        return Command::Lesson(phrase);
    }
    Command::Unknown
}

/// Words that interrupt whatever the assistant is doing.
pub fn is_stop(input: &str) -> bool {
    matches!(
        normalize(input).as_str(),
        "para" | "pare" | "parar" | "cancelar" | "cancela"
    )
}

/// If `input` starts with one of the prefixes, returns the rest with its original
/// spelling (accents and capitals matter in a web search).
fn after(input: &str, prefixes: &[&str]) -> Option<String> {
    let words: Vec<&str> = input.split_whitespace().collect();
    prefixes.iter().find_map(|prefix| {
        let count = prefix.split(' ').count();
        if words.len() <= count || normalize(&words[..count].join(" ")) != *prefix {
            return None;
        }
        Some(words[count..].join(" "))
    })
}

/// Address of a web search for `query`.
pub fn search_url(query: &str) -> String {
    let mut url = String::from("https://www.google.com/search?q=");
    for byte in query.bytes() {
        match byte {
            b'a'..=b'z' | b'A'..=b'Z' | b'0'..=b'9' | b'-' | b'_' | b'.' => {
                url.push(char::from(byte))
            }
            b' ' => url.push('+'),
            _ => url.push_str(&format!("%{byte:02X}")),
        }
    }
    url
}

#[cfg(test)]
mod tests {
    use super::*;

    fn app(id: &str) -> &'static App {
        catalog::by_id(id).expect("known app")
    }

    #[test]
    fn opens_and_teaches_are_different() {
        assert_eq!(parse("Ábreme Word"), Command::Open(app("word")));
        assert_eq!(
            parse("abre el bloc de notas"),
            Command::Open(app("notepad"))
        );
        assert_eq!(parse("Quiero abrir Word."), Command::Teach(app("word")));
    }

    #[test]
    fn search_keeps_the_original_spelling() {
        assert_eq!(
            parse("Busca natilla de Navidad"),
            Command::Search("natilla de Navidad".into())
        );
    }

    #[test]
    fn other_commands() {
        assert_eq!(
            parse("¿Dónde está Archivo?"),
            Command::Show("Archivo".into())
        );
        assert_eq!(
            parse("enséñame a guardar un documento"),
            Command::Lesson("guardar un documento".into())
        );
        assert_eq!(parse("Salir"), Command::Quit);
    }

    #[test]
    fn programs_outside_the_catalog_are_never_opened() {
        assert_eq!(parse("abre cmd"), Command::Unknown);
        assert_eq!(parse("abre"), Command::Unknown);
    }

    #[test]
    fn stop_words_are_exact() {
        assert!(is_stop("Pare"));
        assert!(!is_stop("busca para qué sirve"));
    }

    #[test]
    fn search_url_is_encoded() {
        assert_eq!(
            search_url("año & más"),
            "https://www.google.com/search?q=a%C3%B1o+%26+m%C3%A1s"
        );
    }
}
