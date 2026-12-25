//! Decides what to do with each sentence.

use crate::catalog::App;
use crate::command::{self, Command};
use crate::lesson::{self, Lesson};
use crate::messages as msg;
use crate::ports::{Desktop, Guide, GuideOutcome, Place, Speaker};

#[derive(Debug, PartialEq, Eq)]
pub enum Flow {
    Continue,
    Quit,
}

pub struct Assistant<D, G, S> {
    desktop: D,
    guide: G,
    speaker: S,
    lessons: Vec<Lesson>,
    last_said: Option<String>,
}

impl<D: Desktop, G: Guide, S: Speaker> Assistant<D, G, S> {
    pub fn new(desktop: D, guide: G, speaker: S) -> Self {
        Self {
            desktop,
            guide,
            speaker,
            lessons: lesson::built_in(),
            last_said: None,
        }
    }

    /// Whether a sentence is meant for Axel. Used to ignore background talk.
    pub fn understands(&self, input: &str) -> bool {
        match command::parse(input) {
            Command::Unknown => self.find_lesson(input).is_some() || needs_ai(input),
            Command::Lesson(phrase) => self.find_lesson(&phrase).is_some() || needs_ai(input),
            _ => true,
        }
    }

    fn find_lesson(&self, phrase: &str) -> Option<usize> {
        self.lessons.iter().position(|l| l.matches(phrase))
    }

    pub fn greet(&mut self) {
        self.say(msg::GREETING);
    }

    pub fn handle(&mut self, input: &str) -> Flow {
        match command::parse(input) {
            Command::Open(app) => self.open(app),
            Command::Teach(app) => self.run(&Lesson::open_app(app)),
            Command::Search(query) => {
                self.say(&msg::searching(&query));
                if !self.desktop.open(&command::search_url(&query)) {
                    self.say(&msg::could_not_open("el navegador"));
                }
            }
            Command::Show(name) => {
                self.say(&msg::point_at(&name));
                self.click(&[name], Place::Window);
            }
            Command::Lesson(phrase) => self.lesson(&phrase),
            Command::Repeat => {
                let text = self
                    .last_said
                    .clone()
                    .unwrap_or_else(|| msg::NOTHING_TO_REPEAT.into());
                self.speaker.say(&text);
            }
            Command::Help => self.say(msg::HELP),
            Command::Quit => {
                self.say(msg::GOODBYE);
                return Flow::Quit;
            }
            Command::Unknown => self.lesson(input),
        }
        Flow::Continue
    }

    fn say(&mut self, text: &str) {
        self.last_said = Some(text.to_owned());
        self.speaker.say(text);
    }

    fn open(&mut self, app: &App) {
        self.say(&msg::opening(app.name));
        if !self.desktop.open(app.target) {
            self.say(&msg::could_not_open(app.name));
        }
    }

    fn lesson(&mut self, phrase: &str) {
        match self.find_lesson(phrase) {
            Some(index) => {
                // Borrow the lesson list apart from `self` while running it.
                let lessons = std::mem::take(&mut self.lessons);
                if let Some(lesson) = lessons.get(index) {
                    self.run(lesson);
                }
                self.lessons = lessons;
            }
            None if needs_ai(phrase) => self.say(msg::NEEDS_AI),
            None => self.say(msg::UNKNOWN),
        }
    }

    /// Runs the steps in order and stops at the first one that does not work out.
    fn run(&mut self, lesson: &Lesson) {
        for step in &lesson.steps {
            self.say(&step.say);
            if let Some(app) = step.open.as_deref().and_then(crate::catalog::by_id) {
                if !self.desktop.open(app.target) {
                    self.say(&msg::could_not_open(app.name));
                    return;
                }
            }
            if !step.click.is_empty() && !self.click(&step.click, step.place) {
                return;
            }
        }
        self.say(msg::WELL_DONE);
    }

    fn click(&mut self, names: &[String], place: Place) -> bool {
        let problem = match self.guide.point_and_wait(names, place) {
            GuideOutcome::Clicked => return true,
            GuideOutcome::Cancelled => msg::CANCELLED,
            GuideOutcome::TimedOut => msg::TIMED_OUT,
            GuideOutcome::NotFound => msg::NOT_FOUND,
        };
        self.say(problem);
        false
    }
}

/// Requests that only a language model could answer.
fn needs_ai(input: &str) -> bool {
    crate::text::normalize(input).contains("formula")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Default)]
    struct FakeDesktop(Vec<String>);
    impl Desktop for FakeDesktop {
        fn open(&mut self, target: &str) -> bool {
            self.0.push(target.to_owned());
            true
        }
    }

    struct FakeGuide {
        outcome: GuideOutcome,
        asked: Vec<Place>,
    }
    impl Guide for FakeGuide {
        fn point_and_wait(&mut self, _: &[String], place: Place) -> GuideOutcome {
            self.asked.push(place);
            self.outcome
        }
    }

    #[derive(Default)]
    struct FakeSpeaker(Vec<String>);
    impl Speaker for FakeSpeaker {
        fn say(&mut self, text: &str) {
            self.0.push(text.to_owned());
        }
    }

    fn assistant(outcome: GuideOutcome) -> Assistant<FakeDesktop, FakeGuide, FakeSpeaker> {
        let guide = FakeGuide {
            outcome,
            asked: Vec::new(),
        };
        Assistant::new(FakeDesktop::default(), guide, FakeSpeaker::default())
    }

    #[test]
    fn open_goes_straight_to_the_desktop() {
        let mut a = assistant(GuideOutcome::Clicked);
        a.handle("abre word");
        assert_eq!(a.desktop.0, ["winword"]);
        assert!(a.guide.asked.is_empty());
    }

    #[test]
    fn teaching_points_at_start_and_then_the_app() {
        let mut a = assistant(GuideOutcome::Clicked);
        a.handle("quiero abrir word");
        assert!(a.desktop.0.is_empty());
        assert_eq!(a.guide.asked, [Place::Taskbar, Place::Window]);
        assert_eq!(a.speaker.0.last().map(String::as_str), Some(msg::WELL_DONE));
    }

    #[test]
    fn a_lesson_stops_when_the_person_cancels() {
        let mut a = assistant(GuideOutcome::Cancelled);
        a.handle("enséñame a guardar un documento");
        assert_eq!(a.guide.asked.len(), 1);
        assert_eq!(a.speaker.0.last().map(String::as_str), Some(msg::CANCELLED));
    }

    #[test]
    fn office_tasks_work_without_ai() {
        let mut a = assistant(GuideOutcome::Clicked);
        a.handle("poner la negrita");
        a.handle("enséñame a insertar una imagen");
        assert_eq!(a.guide.asked.len(), 3);
    }

    #[test]
    fn everyday_words_reach_the_lessons() {
        let a = assistant(GuideOutcome::Clicked);
        for phrase in [
            "no veo las letras",
            "me pone una foto",
            "como pongo negrita",
            "oye axel, imprime esto por favor",
            "quiero sumar estos números",
        ] {
            assert!(a.understands(phrase), "{phrase}");
        }
        assert!(!a.understands("como estas"));
    }

    #[test]
    fn background_talk_is_ignored_and_formulas_wait_for_ai() {
        let mut a = assistant(GuideOutcome::Clicked);
        assert!(!a.understands("quiero comer algo"));
        assert!(!a.understands("mañana llueve"));
        assert!(a.understands("hazme una fórmula"));
        a.handle("hazme una fórmula");
        assert_eq!(a.speaker.0, [msg::NEEDS_AI]);
    }

    #[test]
    fn repeat_says_the_last_sentence_again() {
        let mut a = assistant(GuideOutcome::Clicked);
        a.handle("ayuda");
        a.handle("repite");
        assert_eq!(a.speaker.0, [msg::HELP, msg::HELP]);
    }
}
