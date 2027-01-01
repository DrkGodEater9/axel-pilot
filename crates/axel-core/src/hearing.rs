//! Clean-up of what a speech service returns.

use crate::text::normalize;

/// Phrases speech models invent out of noise or silence.
const INVENTED: &[&str] = &[
    "subtitulos",
    "amara.org",
    "gracias por ver",
    "suscribete",
    "suscribanse",
];

/// The sentence without noise artefacts, or `None` if nothing was really said.
pub fn clean(transcript: &str) -> Option<String> {
    let text = transcript.trim().trim_end_matches('.').trim();
    let plain = normalize(text);
    if !plain.chars().any(char::is_alphanumeric) || INVENTED.iter().any(|p| plain.contains(p)) {
        return None;
    }
    Some(text.to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn drops_invented_text() {
        assert_eq!(clean(" Abre Word. ").as_deref(), Some("Abre Word"));
        assert_eq!(clean("Subtítulos realizados por la comunidad"), None);
        assert_eq!(clean("..."), None);
    }
}
