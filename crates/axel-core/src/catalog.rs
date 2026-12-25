//! The closed list of programs the assistant is allowed to open.

use crate::text::normalize;

/// A program the assistant may open.
#[derive(Debug, PartialEq, Eq)]
pub struct App {
    pub id: &'static str,
    /// Name shown and spoken to the person.
    pub name: &'static str,
    /// What Windows is asked to open. Never built from user input.
    pub target: &'static str,
    /// Ways people call it, already normalized.
    aliases: &'static [&'static str],
}

pub const APPS: &[App] = &[
    App {
        id: "word",
        name: "Word",
        target: "winword",
        aliases: &["word", "guor", "wor", "uord"],
    },
    App {
        id: "excel",
        name: "Excel",
        target: "excel",
        aliases: &["excel"],
    },
    App {
        id: "powerpoint",
        name: "PowerPoint",
        target: "powerpnt",
        aliases: &["powerpoint", "power point", "pawer point", "diapositivas"],
    },
    App {
        id: "notepad",
        name: "Bloc de notas",
        target: "notepad",
        aliases: &["bloc de notas", "notas"],
    },
    App {
        id: "calculator",
        name: "Calculadora",
        target: "calc",
        aliases: &["calculadora"],
    },
    App {
        id: "paint",
        name: "Paint",
        target: "mspaint",
        aliases: &["paint", "dibujo"],
    },
    App {
        id: "chrome",
        name: "Chrome",
        target: "chrome",
        aliases: &["chrome", "google chrome", "crom", "google"],
    },
    App {
        id: "edge",
        name: "Edge",
        target: "msedge",
        aliases: &["edge", "internet", "el internet", "navegador"],
    },
];

/// Finds a program by what the person called it, ignoring a leading article.
pub fn find(spoken: &str) -> Option<&'static App> {
    let spoken = normalize(spoken);
    let mut name = spoken.as_str();
    for filler in ["el ", "la ", "programa ", "aplicacion "] {
        name = name.strip_prefix(filler).unwrap_or(name);
    }
    APPS.iter()
        .find(|app| app.aliases.iter().any(|&a| a == name || a == spoken))
}

pub fn by_id(id: &str) -> Option<&'static App> {
    APPS.iter().find(|app| app.id == id)
}
