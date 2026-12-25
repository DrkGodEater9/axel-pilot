//! Platform-independent logic: matching what a person says to an on-screen control.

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
    } else if name.starts_with(&wanted) {
        20
    } else if name.contains(&wanted) {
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
