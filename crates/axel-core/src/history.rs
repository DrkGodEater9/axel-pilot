//! What was said, kept only on this PC, one JSON line per sentence.

use std::fs;
use std::io::Write;
use std::path::PathBuf;

use serde::{Deserialize, Serialize};

/// Old sentences are dropped beyond this.
const MOST: usize = 400;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Entry {
    pub axel: bool,
    pub text: String,
}

#[derive(Debug, Clone, Default)]
pub struct History {
    file: Option<PathBuf>,
}

impl History {
    /// Without a file nothing is kept.
    pub fn new(file: Option<PathBuf>) -> Self {
        Self { file }
    }

    /// Oldest first.
    pub fn entries(&self) -> Vec<Entry> {
        let Some(text) = self.file.as_ref().and_then(|f| fs::read_to_string(f).ok()) else {
            return Vec::new();
        };
        text.lines()
            .filter_map(|line| serde_json::from_str(line).ok())
            .collect()
    }

    pub fn add(&self, axel: bool, text: &str) {
        let Some(file) = &self.file else { return };
        let entry = Entry {
            axel,
            text: text.to_owned(),
        };
        let Ok(line) = serde_json::to_string(&entry) else {
            return;
        };
        if let Some(folder) = file.parent() {
            let _ = fs::create_dir_all(folder);
        }
        // Losing a line of history is not worth interrupting the person.
        if let Ok(mut f) = fs::OpenOptions::new().create(true).append(true).open(file) {
            let _ = writeln!(f, "{line}");
        }
    }

    /// Keeps the file small; call once at start.
    pub fn trim(&self) {
        let entries = self.entries();
        let Some(file) = &self.file else { return };
        if entries.len() <= MOST {
            return;
        }
        let kept: String = entries[entries.len() - MOST..]
            .iter()
            .filter_map(|e| serde_json::to_string(e).ok())
            .map(|line| line + "\n")
            .collect();
        let _ = fs::write(file, kept);
    }

    pub fn clear(&self) {
        if let Some(file) = &self.file {
            let _ = fs::remove_file(file);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keeps_trims_and_clears() {
        let file = std::env::temp_dir().join(format!("axel-history-{}", std::process::id()));
        let history = History::new(Some(file));
        history.clear();
        for n in 0..MOST + 5 {
            history.add(n % 2 == 1, &n.to_string());
        }
        history.trim();
        let entries = history.entries();
        assert_eq!(entries.len(), MOST);
        assert_eq!(entries[0].text, "5");
        history.clear();
        assert!(history.entries().is_empty());
    }
}
