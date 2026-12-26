//! Text normalization and matching of control names.

/// Lowercases, removes Spanish accents and drops the `&` used for keyboard shortcuts.
pub fn normalize(text: &str) -> String {
    text.trim()
        .chars()
        .filter(|&c| c != '&')
        .flat_map(char::to_lowercase)
        .map(|c| match c {
            'á' => 'a',
            'é' => 'e',
            'í' => 'i',
            'ó' => 'o',
            'ú' | 'ü' => 'u',
            other => other,
        })
        .collect()
}

/// A button name is short; a tab or file title that mentions the word is not.
const MOST_EXTRA: usize = 16;

fn has_words(name: &str, wanted: &str) -> bool {
    let edge = |c: Option<char>| !c.is_some_and(char::is_alphanumeric);
    name.match_indices(wanted).any(|(at, _)| {
        edge(name[..at].chars().next_back()) && edge(name[at + wanted.len()..].chars().next())
    })
}

/// Scores how well a control name matches the wanted text. `None` means no match.
///
/// Exact matches beat prefixes, which beat partial matches. Among equals,
/// clickable controls (buttons, menu items, tabs) win.
pub fn score(control_name: &str, wanted: &str, clickable: bool) -> Option<u8> {
    let name = normalize(control_name);
    let wanted = normalize(wanted);
    if name.is_empty() || wanted.is_empty() {
        return None;
    }
    let base = if name == wanted {
        30
    } else if name
        .strip_prefix(&wanted)
        .is_some_and(|rest| !rest.starts_with(char::is_alphanumeric))
    {
        20
    } else if name.len() <= wanted.len() + MOST_EXTRA && has_words(&name, &wanted) {
        10
    } else {
        return None;
    };
    Some(base + if clickable { 5 } else { 0 })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalize_ignores_case_accents_and_shortcut_marks() {
        assert_eq!(normalize("  &Árbol Útil "), "arbol util");
    }

    #[test]
    fn exact_beats_prefix_beats_partial() {
        let exact = score("Archivo", "archivo", false);
        let prefix = score("Archivo nuevo", "archivo", false);
        let partial = score("Abrir archivo", "archivo", false);
        assert!(exact > prefix && prefix > partial);
    }

    #[test]
    fn a_word_inside_another_or_in_a_long_title_is_not_the_button() {
        assert_eq!(score("Cambiar password", "word", true), None);
        assert_eq!(score("WordPad", "word", true), None);
        assert_eq!(
            score(
                "feat: add lessons for Word and Excel - GitHub",
                "word",
                true
            ),
            None
        );
        assert!(score("Word, Aplicación", "word", true).is_some());
    }

    #[test]
    fn clickable_wins_a_tie() {
        assert!(score("Guardar", "guardar", true) > score("Guardar", "guardar", false));
    }

    #[test]
    fn empty_or_unrelated_text_does_not_match() {
        assert_eq!(score("", "guardar", true), None);
        assert_eq!(score("Guardar", "   ", true), None);
        assert_eq!(score("Imprimir", "guardar", true), None);
    }
}
