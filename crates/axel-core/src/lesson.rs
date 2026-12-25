//! Step-by-step lessons. Written ones live in `lessons/` as TOML files.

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

const BUILT_IN: &[&str] = &[include_str!("../../../lessons/es/save-document.toml")];

/// Lessons shipped inside the program. A test guarantees they are all valid.
pub fn built_in() -> Vec<Lesson> {
    BUILT_IN
        .iter()
        .filter_map(|source| parse(source).ok())
        .collect()
}

pub fn parse(source: &str) -> Result<Lesson, String> {
    let lesson: Lesson = toml::from_str(source).map_err(|e| e.to_string())?;
    if lesson.steps.is_empty() {
        return Err("a lesson needs at least one step".into());
    }
    if let Some(id) = lesson
        .steps
        .iter()
        .filter_map(|s| s.open.as_deref())
        .find(|id| catalog::by_id(id).is_none())
    {
        return Err(format!("unknown app: {id}"));
    }
    Ok(lesson)
}

impl Lesson {
    pub fn matches(&self, phrase: &str) -> bool {
        let phrase = normalize(phrase);
        self.phrases.iter().any(|p| normalize(p) == phrase)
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
        assert!(parse("phrases=[\"x\"]\n[[steps]]\nsay=\"a\"\nopen=\"cmd\"").is_err());
        assert!(parse("phrases=[\"x\"]\n[[steps]]\nsay=\"a\"\nrun=\"cmd\"").is_err());
    }
}
