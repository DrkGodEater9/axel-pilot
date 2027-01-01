//! Tells Axel's own voice, picked up by the microphone, from the person's.

use std::time::{Duration, Instant};

use crate::call::NAMES;
use crate::text::normalize;

#[derive(Default)]
pub struct Echo {
    /// What was said lately and until when it may still be heard.
    said: Vec<(Instant, String)>,
    /// When the speakers should go quiet.
    until: Option<Instant>,
}

fn words(text: &str) -> Vec<String> {
    normalize(text)
        .split(|c: char| !c.is_alphanumeric())
        .filter(|w| !w.is_empty())
        .map(str::to_owned)
        .collect()
}

impl Echo {
    pub fn saying(&mut self, text: &str, interrupting: bool, now: Instant) {
        let length = u64::try_from(text.chars().count()).unwrap_or(0);
        let start = self
            .until
            .filter(|&end| !interrupting && end > now)
            .unwrap_or(now);
        let end = start + Duration::from_millis(length * 80);
        self.until = Some(end);
        self.said.retain(|(last, _)| *last > now);
        // Recognition arrives a few seconds after the sound.
        self.said
            .push((end + Duration::from_secs(5), words(text).join(" ")));
    }

    /// Whether `heard` is just Axel. With echo cancelling little of it gets
    /// through, so only long matches count and short orders are never dropped.
    pub fn is_own_voice(&self, heard: &str, cancelled: bool, now: Instant) -> bool {
        let heard = words(heard);
        let said: String = self
            .said
            .iter()
            .filter(|(last, _)| *last > now)
            .map(|(_, text)| format!(" {text} "))
            .collect();
        // His own name coming back would pass for the person calling him.
        if heard.len() >= 2
            && heard.iter().any(|w| NAMES.contains(&w.as_str()))
            && said.contains(&format!(" {} ", heard.join(" ")))
        {
            return true;
        }
        let (least, share) = if cancelled { (4, 0.8) } else { (2, 0.6) };
        if heard.len() < least {
            return false;
        }
        let pairs = heard.len() - 1;
        let found = heard
            .windows(2)
            .filter(|p| said.contains(&format!(" {} {} ", p[0], p[1])))
            .count();
        found as f32 >= share * pairs as f32
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hearing_itself_say_its_name_is_not_a_call() {
        let now = Instant::now();
        let mut echo = Echo::default();
        echo.saying("Hola, soy Axel.", true, now);
        assert!(echo.is_own_voice("soy Axel", true, now));
        assert!(!echo.is_own_voice("Axel", true, now));
        assert!(!echo.is_own_voice("Axel abre Word", true, now));
    }

    #[test]
    fn its_own_sentence_is_dropped_but_not_the_persons() {
        let now = Instant::now();
        let mut echo = Echo::default();
        echo.saying(
            "Haga clic en el botón Inicio, el que está brillando.",
            true,
            now,
        );
        for cancelled in [false, true] {
            assert!(echo.is_own_voice("haga clic en el botón inicio", cancelled, now));
            assert!(!echo.is_own_voice("pare", cancelled, now));
            assert!(!echo.is_own_voice("mejor abre la calculadora", cancelled, now));
        }
        let later = now + Duration::from_secs(60);
        assert!(!echo.is_own_voice("haga clic en el botón inicio", false, later));
    }
}
