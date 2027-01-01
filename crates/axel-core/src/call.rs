//! Whether a spoken sentence is for Axel: the microphone also hears the
//! television and other people, so he is called by name or with a button.

use crate::text::normalize;

/// The name and the ways speech recognition writes it.
pub(crate) const NAMES: &[&str] = &["axel", "aksel", "acsel", "axl"];
const GREETINGS: &[&str] = &["hola", "oye", "oiga", "ey", "hey"];

fn plain(word: &str) -> String {
    normalize(word.trim_matches(|c: char| !c.is_alphanumeric()))
}

/// The request without the name, or `None` if Axel was not named. An empty
/// request means the person only called him.
pub fn for_axel(sentence: &str) -> Option<String> {
    let mut words: Vec<&str> = sentence.split_whitespace().collect();
    let at = words
        .iter()
        .position(|w| NAMES.contains(&plain(w).as_str()))?;
    words.remove(at);
    // "Oye Axel, ..." leaves a greeting that is not part of the request.
    if at > 0 && GREETINGS.contains(&plain(words[at - 1]).as_str()) {
        words.remove(at - 1);
    }
    let rest = words.join(" ");
    Some(rest.trim_matches(|c: char| !c.is_alphanumeric()).to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_sentences_with_the_name_count() {
        assert_eq!(
            for_axel("Oye Axel, abre Word").as_deref(),
            Some("abre Word")
        );
        assert_eq!(
            for_axel("abre la calculadora, Axel.").as_deref(),
            Some("abre la calculadora")
        );
        assert_eq!(for_axel("Hola Áxel").as_deref(), Some(""));
        assert_eq!(for_axel("mañana va a llover"), None);
        assert_eq!(for_axel("los taxis de la ciudad"), None);
    }
}
