//! The programs the assistant may open: a few it knows by heart plus whatever
//! is installed on this PC. Nothing else is ever run.

use crate::text::normalize;

/// A program the assistant may open.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct App {
    /// Short name used by written lessons; empty for installed programs.
    pub id: &'static str,
    /// Name shown and spoken to the person.
    pub name: String,
    /// What Windows is asked to open. Never built from what the person says.
    pub target: String,
    /// Ways people call it, already normalized.
    aliases: Vec<String>,
}

/// id, name, target and ways of calling it (including how speech is misheard).
const KNOWN: &[(&str, &str, &str, &[&str])] = &[
    ("word", "Word", "winword", &["word", "guor", "wor", "uord"]),
    ("excel", "Excel", "excel", &["excel"]),
    (
        "powerpoint",
        "PowerPoint",
        "powerpnt",
        &["powerpoint", "power point", "pawer point", "diapositivas"],
    ),
    (
        "notepad",
        "Bloc de notas",
        "notepad",
        &["bloc de notas", "notas"],
    ),
    ("calculator", "Calculadora", "calc", &["calculadora"]),
    ("paint", "Paint", "mspaint", &["paint", "dibujo"]),
    (
        "chrome",
        "Chrome",
        "chrome",
        &["chrome", "google chrome", "crom", "google"],
    ),
    (
        "edge",
        "Edge",
        "msedge",
        &["edge", "internet", "el internet", "navegador"],
    ),
];

/// Entries of the Start menu that are not programs a person asks for.
const NOT_APPS: &[&str] = &[
    "desinstalar",
    "uninstall",
    "readme",
    "leame",
    "documentation",
    "documentacion",
    "manual de",
    "release notes",
];

/// Words makers add before the name people use.
const MAKERS: &[&str] = &["microsoft ", "google ", "adobe ", "mozilla "];

pub struct Catalog {
    apps: Vec<App>,
    known: usize,
}

impl Default for Catalog {
    fn default() -> Self {
        let apps: Vec<App> = KNOWN
            .iter()
            .map(|&(id, name, target, aliases)| App {
                id,
                name: name.to_owned(),
                target: target.to_owned(),
                aliases: aliases.iter().map(|&a| a.to_owned()).collect(),
            })
            .collect();
        let known = apps.len();
        Self { apps, known }
    }
}

impl Catalog {
    /// Replaces the installed programs with `installed`, as `(name, target)`.
    pub fn set_installed(&mut self, installed: Vec<(String, String)>) {
        self.apps.truncate(self.known);
        for (name, target) in installed {
            let clean = normalize(&name);
            if clean.is_empty()
                || NOT_APPS.iter().any(|word| clean.contains(word))
                || self
                    .apps
                    .iter()
                    .any(|a| normalize(&a.name) == clean || a.aliases.contains(&clean))
            {
                continue;
            }
            let mut aliases = vec![clean.clone()];
            if let Some(short) = MAKERS.iter().find_map(|m| clean.strip_prefix(m)) {
                aliases.push(short.to_owned());
            }
            self.apps.push(App {
                id: "",
                name,
                target,
                aliases,
            });
        }
    }

    pub fn names(&self) -> impl Iterator<Item = &str> {
        self.apps.iter().map(|a| a.name.as_str())
    }

    pub fn by_id(&self, id: &str) -> Option<&App> {
        self.apps.iter().find(|app| !id.is_empty() && app.id == id)
    }

    /// Finds a program by what the person called it: the exact name, a word of
    /// it that no other program has, or a name heard almost right.
    pub fn find(&self, spoken: &str) -> Option<&App> {
        let spoken = normalize(spoken);
        let mut name = spoken.as_str();
        for filler in ["el ", "la ", "programa ", "aplicacion ", "app "] {
            name = name.strip_prefix(filler).unwrap_or(name);
        }
        if name.is_empty() {
            return None;
        }
        self.apps
            .iter()
            .find(|app| app.aliases.iter().any(|a| a == name || *a == spoken))
            .or_else(|| self.only(|alias| name.len() >= 4 && contains_words(alias, name)))
            .or_else(|| self.only(|alias| sounds_like(alias, name)))
    }

    /// The single program with an alias that passes, if there is just one.
    fn only(&self, passes: impl Fn(&str) -> bool) -> Option<&App> {
        let mut found = self
            .apps
            .iter()
            .filter(|app| app.aliases.iter().any(|a| passes(a)));
        let first = found.next()?;
        found.next().is_none().then_some(first)
    }
}

fn contains_words(alias: &str, name: &str) -> bool {
    format!(" {alias} ").contains(&format!(" {name} "))
}

/// Same name except for one letter in five, ignoring spaces.
fn sounds_like(alias: &str, name: &str) -> bool {
    let a: Vec<char> = alias.chars().filter(|c| *c != ' ').collect();
    let b: Vec<char> = name.chars().filter(|c| *c != ' ').collect();
    let allowed = a.len().min(b.len()) / 5;
    if allowed == 0 || a.len().abs_diff(b.len()) > allowed {
        return false;
    }
    let mut row: Vec<usize> = (0..=b.len()).collect();
    for (i, x) in a.iter().enumerate() {
        let mut corner = row[0];
        row[0] = i + 1;
        for (j, y) in b.iter().enumerate() {
            let cost = (corner + usize::from(x != y))
                .min(row[j] + 1)
                .min(row[j + 1] + 1);
            corner = row[j + 1];
            row[j + 1] = cost;
        }
    }
    row[b.len()] <= allowed
}

#[cfg(test)]
mod tests {
    use super::*;

    fn catalog() -> Catalog {
        let mut c = Catalog::default();
        c.set_installed(
            [
                "Spotify",
                "WhatsApp",
                "Adobe Photoshop 2024",
                "Microsoft Teams",
                "Desinstalar Spotify",
                "Word",
            ]
            .map(|n| (n.to_owned(), format!("shell:AppsFolder\\{n}")))
            .to_vec(),
        );
        c
    }

    #[test]
    fn finds_installed_programs_by_the_name_people_use() {
        let c = catalog();
        for (said, name) in [
            ("el spotify", "Spotify"),
            ("watsapp", "WhatsApp"),
            ("photoshop", "Adobe Photoshop 2024"),
            ("teams", "Microsoft Teams"),
        ] {
            assert_eq!(c.find(said).map(|a| a.name.as_str()), Some(name), "{said}");
        }
        assert_eq!(c.find("word").map(|a| a.target.as_str()), Some("winword"));
        assert_eq!(c.find("desinstalar spotify"), None);
        assert_eq!(c.find("nada parecido"), None);
    }
}
