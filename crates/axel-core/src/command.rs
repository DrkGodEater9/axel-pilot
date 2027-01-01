//! Turns a sentence in Spanish into a [`Command`]. No AI involved.

use crate::catalog::{App, Catalog};
use crate::text::normalize;

#[derive(Debug, PartialEq, Eq)]
pub enum Command {
    /// Do it for me.
    Open(App),
    /// Teach me to open it.
    Teach(App),
    /// Asked to open something that is not among the programs.
    Missing(String),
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
    "enseñame como abrir",
    "como entro a",
    "como abrir",
    "quiero abrir",
    "enseñame a abrir",
    "como abro",
    "como se abre",
];
const OPEN: &[&str] = &[
    "abreme",
    "abrame",
    "abrime",
    "abrir",
    "abre",
    "abra",
    "quiero usar",
    "entrar a",
    "entra a",
    "entre a",
];
const SEARCH: &[&str] = &[
    "buscame",
    "busqueme",
    "buscar",
    "busque",
    "busca",
    "investigame",
    "investiga",
];
const SHOW: &[&str] = &[
    "señalame",
    "señala",
    "señale",
    "muestrame",
    "muestreme",
    "enseñame donde esta",
    "donde esta",
    "donde queda",
];
const LESSON: &[&str] = &["enseñame a", "como hago para", "como", "quiero"];

pub fn parse(input: &str, catalog: &Catalog) -> Command {
    let clean = direct(input);
    let clean = clean.as_str();
    match normalize(clean).as_str() {
        "salir" | "adios" | "chao" | "chau" | "hasta luego" | "cierrate" => return Command::Quit,
        "repite" | "repita" | "repitame" | "repitalo" | "otra vez" | "no entendi" | "como dijo" => {
            return Command::Repeat
        }
        "ayuda" | "ayudame" | "que puedes hacer" | "que puede hacer" | "que sabes hacer" => {
            return Command::Help
        }
        _ => {}
    }
    // Order matters: "quiero abrir" must win over "quiero".
    if let Some(app) = after(clean, TEACH).and_then(|rest| catalog.find(&rest).cloned()) {
        return Command::Teach(app);
    }
    if let Some(rest) = after(clean, OPEN) {
        return match catalog.find(&rest) {
            Some(app) => Command::Open(app.clone()),
            None => Command::Missing(rest),
        };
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
        normalize(&direct(input)).as_str(),
        "para"
            | "pare"
            | "parar"
            | "cancelar"
            | "cancela"
            | "detente"
            | "detengase"
            | "alto"
            | "ya no"
            | "basta"
            | "silencio"
            | "callese"
            | "callate"
    )
}

/// A word without the punctuation around it, ready to compare.
fn bare(word: &str) -> String {
    normalize(word.trim_matches(|c: char| !c.is_alphanumeric()))
}

/// Removes greetings and courtesies: "oye Axel, me puedes abrir Word, por favor"
/// means the same as "abrir Word".
pub(crate) fn direct(input: &str) -> String {
    const OPENERS: &[&str] = &[
        "oye", "hola", "axel", "porfa", "porfavor", "puedes", "puede", "podrias", "podria", "me",
        "necesito", "ayudame", "ayudas",
    ];
    let mut words: Vec<&str> = input.split_whitespace().collect();
    loop {
        match words.as_slice() {
            [first, second, rest @ ..] if bare(first) == "por" && bare(second) == "favor" => {
                words = rest.to_vec()
            }
            [first, second, rest @ ..]
                if matches!(bare(first).as_str(), "ayudame" | "ayudas") && bare(second) == "a" =>
            {
                words = rest.to_vec()
            }
            [first, rest @ ..] if !rest.is_empty() && OPENERS.contains(&bare(first).as_str()) => {
                words = rest.to_vec()
            }
            [rest @ .., first, second] if bare(first) == "por" && bare(second) == "favor" => {
                words = rest.to_vec()
            }
            [rest @ .., last]
                if !rest.is_empty()
                    && matches!(bare(last).as_str(), "porfa" | "porfavor" | "axel") =>
            {
                words = rest.to_vec()
            }
            _ => break,
        }
    }
    words
        .join(" ")
        .trim_matches(|c| "¿?¡!.,".contains(c))
        .trim()
        .to_owned()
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

    fn app(id: &str) -> App {
        Catalog::default().by_id(id).expect("known app").clone()
    }

    fn parse(input: &str) -> Command {
        super::parse(input, &Catalog::default())
    }

    #[test]
    fn courtesies_and_other_words_mean_the_same() {
        for phrase in [
            "Oye Axel, me puedes abrir Word, por favor",
            "necesito abrir el programa Word",
            "quiero usar Word",
            "¿Ábrame Word?",
        ] {
            assert_eq!(parse(phrase), Command::Open(app("word")), "{phrase}");
        }
        assert_eq!(parse("¿cómo entro a Word?"), Command::Teach(app("word")));
        assert_eq!(parse("chao"), Command::Quit);
        assert_eq!(parse("no entendí"), Command::Repeat);
        assert_eq!(
            parse("por favor búsqueme recetas"),
            Command::Search("recetas".into())
        );
        assert!(is_stop("Axel, detente por favor"));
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
        assert_eq!(parse("abre cmd"), Command::Missing("cmd".into()));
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
