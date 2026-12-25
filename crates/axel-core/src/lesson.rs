//! Step-by-step lessons. Written ones live in `lessons/` as TOML files.

use crate::command::direct;
use serde::Deserialize;

use crate::catalog::{self, App};
use crate::ports::Place;
use crate::text::normalize;

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Lesson {
    /// Phrases that ask for this lesson.
    pub phrases: Vec<String>,
    pub steps: Vec<Step>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Step {
    pub say: String,
    /// Catalog id of a program to open for the person.
    pub open: Option<String>,
    /// Names the button may have; the person clicks it.
    #[serde(default)]
    pub click: Vec<String>,
    #[serde(default)]
    pub place: Place,
}

const BUILT_IN: &[&str] = &[
    include_str!("../../../lessons/es/notepad.toml"),
    include_str!("../../../lessons/es/word.toml"),
    include_str!("../../../lessons/es/excel.toml"),
    include_str!("../../../lessons/es/powerpoint.toml"),
];

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct LessonFile {
    lesson: Vec<Lesson>,
}

/// Lessons shipped inside the program. A test guarantees they are all valid.
pub fn built_in() -> Vec<Lesson> {
    BUILT_IN
        .iter()
        .filter_map(|source| parse(source).ok())
        .flatten()
        .collect()
}

pub fn parse(source: &str) -> Result<Vec<Lesson>, String> {
    let file: LessonFile = toml::from_str(source).map_err(|e| e.to_string())?;
    for lesson in &file.lesson {
        if lesson.steps.is_empty() {
            return Err("a lesson needs at least one step".into());
        }
        let unknown = lesson
            .steps
            .iter()
            .filter_map(|s| s.open.as_deref())
            .find(|id| catalog::by_id(id).is_none());
        if let Some(id) = unknown {
            return Err(format!("unknown app: {id}"));
        }
    }
    Ok(file.lesson)
}

/// The bare idea of a phrase: no courtesies or articles, and one word for each
/// meaning, so "me pone una foto" equals "insertar una imagen".
fn essence(phrase: &str) -> String {
    normalize(&direct(phrase))
        .split_whitespace()
        .filter_map(|word| match word {
            "el" | "la" | "los" | "las" | "un" | "una" | "mi" | "me" => None,
            "pongo" | "pon" | "ponga" | "pone" | "insertar" | "inserto" | "meter" | "meto"
            | "añadir" | "añado" | "agregar" | "agrego" => Some("poner"),
            "foto" | "fotografia" => Some("imagen"),
            "letras" => Some("letra"),
            "sumo" | "sume" => Some("sumar"),
            "ordeno" | "ordene" => Some("ordenar"),
            "imprimo" | "imprima" | "imprime" => Some("imprimir"),
            "guardo" | "guarde" => Some("guardar"),
            "centro" | "centre" => Some("centrar"),
            "agrando" | "agrande" | "aumentar" | "aumento" => Some("agrandar"),
            other => Some(other),
        })
        .collect::<Vec<_>>()
        .join(" ")
}

impl Lesson {
    pub fn matches(&self, phrase: &str) -> bool {
        let phrase = essence(phrase);
        self.phrases.iter().any(|p| essence(p) == phrase)
    }

    /// Lesson that teaches how to open any catalog program from the Start menu.
    pub fn open_app(app: &App) -> Self {
        let click = |say: String, names: &[&str], place| Step {
            say,
            open: None,
            click: names.iter().map(|&n| n.to_owned()).collect(),
            place,
        };
        Lesson {
            phrases: Vec::new(),
            steps: vec![
                click(
                    "Haga clic en el botón Inicio, el que está brillando.".into(),
                    &["Inicio", "Start"],
                    Place::Taskbar,
                ),
                click(
                    format!(
                        "Ahora haga clic en {}. Si no lo ve, escriba su nombre.",
                        app.name
                    ),
                    &[app.name],
                    Place::Window,
                ),
            ],
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_built_in_lesson_is_valid() {
        for source in BUILT_IN {
            parse(source).expect("built-in lesson");
        }
    }

    #[test]
    fn unknown_apps_and_fields_are_rejected() {
        let start = "[[lesson]]\nphrases=[\"x\"]\n[[lesson.steps]]\nsay=\"a\"\n";
        assert!(parse(&format!("{start}open=\"cmd\"")).is_err());
        assert!(parse(&format!("{start}run=\"cmd\"")).is_err());
    }

    #[test]
    fn no_two_lessons_share_a_phrase() {
        let lessons = built_in();
        for (index, lesson) in lessons.iter().enumerate() {
            for phrase in &lesson.phrases {
                let first = lessons.iter().position(|l| l.matches(phrase));
                assert_eq!(first, Some(index), "{phrase}");
            }
        }
    }
}
