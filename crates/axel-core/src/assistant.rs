//! Decides what to do with each sentence.

use std::time::Duration;

use crate::catalog::App;
use crate::command::{self, Command};
use crate::lesson::{self, Lesson};
use crate::messages as msg;
use crate::ports::{Desktop, Guide, GuideOutcome, Place, Speaker};

const SEARCH: Duration = Duration::from_secs(10);
/// A first look in the Start menu, before asking the person to type the name.
const GLANCE: Duration = Duration::from_secs(4);
/// Enough for a slow typist.
const TYPING: Duration = Duration::from_secs(40);
/// Office takes long to start on old disks.
const STARTING: Duration = Duration::from_secs(30);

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
            Command::Teach(app) => self.teach(app),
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

    /// Teaches to open a program, checking on screen how each step went.
    fn teach(&mut self, app: &App) {
        let name = [app.name.to_owned()];
        if self.desktop.wait_open(app, Duration::ZERO) {
            self.say(&msg::already_open(app.name));
            self.click_within(&name, Place::Taskbar, SEARCH);
            return;
        }

        self.say(msg::PRESS_START);
        let start = ["Inicio".to_owned(), "Start".to_owned()];
        if !self.click(&start, Place::Taskbar) {
            return;
        }

        self.say(&msg::now_click(app.name));
        let mut outcome = self.guide.point_and_wait(&name, Place::Window, GLANCE);
        if outcome == GuideOutcome::NotFound {
            self.say(&msg::type_name(app.name));
            outcome = self.guide.point_and_wait(&name, Place::Window, TYPING);
        }
        if outcome == GuideOutcome::Cancelled {
            self.say(msg::CANCELLED);
            return;
        }
        // What counts is the program on screen, however the person got there.
        let patience = if outcome == GuideOutcome::Clicked {
            STARTING
        } else {
            Duration::ZERO
        };
        if !self.desktop.wait_open(app, patience) {
            self.say(&msg::did_not_open(app.name));
            return;
        }
        self.say(&msg::is_open(app.name));
        if let Some(blank) = blank_document(app.id) {
            self.offer(blank);
        }
    }

    /// An extra step that is simply skipped when the screen does not show it.
    fn offer(&mut self, names: [&str; 2]) {
        self.say(&msg::blank_page(names[0]));
        let names = names.map(str::to_owned);
        if self.guide.point_and_wait(&names, Place::Window, SEARCH) == GuideOutcome::Clicked {
            self.say(msg::WELL_DONE);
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
        self.click_within(names, place, SEARCH)
    }

    fn click_within(&mut self, names: &[String], place: Place, search: Duration) -> bool {
        let problem = match self.guide.point_and_wait(names, place, search) {
            GuideOutcome::Clicked => return true,
            GuideOutcome::Cancelled => msg::CANCELLED,
            GuideOutcome::TimedOut => msg::TIMED_OUT,
            GuideOutcome::NotFound => msg::NOT_FOUND,
        };
        self.say(problem);
        false
    }
}

/// Button that opens an empty file on the Office start screen.
fn blank_document(app: &str) -> Option<[&'static str; 2]> {
    match app {
        "word" => Some(["Documento en blanco", "Blank document"]),
        "excel" => Some(["Libro en blanco", "Blank workbook"]),
        "powerpoint" => Some(["Presentación en blanco", "Blank Presentation"]),
        _ => None,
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
    struct FakeDesktop {
        opened: Vec<String>,
        /// Answers of `wait_open`, in order; `true` once they run out.
        on_screen: Vec<bool>,
    }
    impl Desktop for FakeDesktop {
        fn open(&mut self, target: &str) -> bool {
            self.opened.push(target.to_owned());
            true
        }
        fn wait_open(&mut self, _: &App, _: Duration) -> bool {
            if self.on_screen.is_empty() {
                true
            } else {
                self.on_screen.remove(0)
            }
        }
    }

    struct FakeGuide {
        /// Used in order; the last one repeats.
        outcomes: Vec<GuideOutcome>,
        asked: Vec<Place>,
    }
    impl Guide for FakeGuide {
        fn point_and_wait(&mut self, _: &[String], place: Place, _: Duration) -> GuideOutcome {
            self.asked.push(place);
            if self.outcomes.len() > 1 {
                self.outcomes.remove(0)
            } else {
                self.outcomes[0]
            }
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
            outcomes: vec![outcome],
            asked: Vec::new(),
        };
        Assistant::new(FakeDesktop::default(), guide, FakeSpeaker::default())
    }

    #[test]
    fn open_goes_straight_to_the_desktop() {
        let mut a = assistant(GuideOutcome::Clicked);
        a.handle("abre word");
        assert_eq!(a.desktop.opened, ["winword"]);
        assert!(a.guide.asked.is_empty());
    }

    #[test]
    fn teaching_checks_that_the_program_really_opened() {
        let mut a = assistant(GuideOutcome::Clicked);
        a.desktop.on_screen = vec![false, true];
        a.handle("quiero abrir word");
        assert!(a.desktop.opened.is_empty());
        // Start, Word, and the blank document.
        assert_eq!(
            a.guide.asked,
            [Place::Taskbar, Place::Window, Place::Window]
        );
        assert!(a.speaker.0.contains(&msg::is_open("Word")));
    }

    #[test]
    fn teaching_asks_to_type_when_the_start_menu_does_not_show_it() {
        let mut a = assistant(GuideOutcome::Clicked);
        a.desktop.on_screen = vec![false, true];
        a.guide.outcomes = vec![
            GuideOutcome::Clicked,
            GuideOutcome::NotFound,
            GuideOutcome::Clicked,
        ];
        a.handle("quiero abrir paint");
        assert!(a.speaker.0.contains(&msg::type_name("Paint")));
        assert_eq!(a.speaker.0.last(), Some(&msg::is_open("Paint")));
    }

    #[test]
    fn teaching_admits_when_the_program_did_not_open() {
        let mut a = assistant(GuideOutcome::Clicked);
        a.desktop.on_screen = vec![false, false];
        a.handle("quiero abrir paint");
        assert_eq!(a.speaker.0.last(), Some(&msg::did_not_open("Paint")));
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
