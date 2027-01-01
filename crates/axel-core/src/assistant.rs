//! Decides what to do with each sentence.

use std::time::Duration;

use crate::brain::{self, Action, Turn};
use crate::catalog::{App, Catalog};
use crate::command::{self, Command};
use crate::history::History;
use crate::lesson::{self, Lesson};
use crate::messages as msg;
use crate::ports::{Desktop, Guide, GuideOutcome, Model, Place, Screen, Speaker};
use crate::text::normalize;

const SEARCH: Duration = Duration::from_secs(10);
/// Finding the program in the Start menu takes a slow reader a while.
const OPENING: Duration = Duration::from_secs(60);
/// A task longer than this is going wrong.
const MOST_STEPS: usize = 8;
/// Earlier sentences the model gets to understand "and now?".
const REMEMBERED: usize = 6;

#[derive(Debug, PartialEq, Eq)]
pub enum Flow {
    Continue,
    Quit,
}

pub struct Assistant<D, G, S, M> {
    desktop: D,
    guide: G,
    speaker: S,
    model: M,
    catalog: Catalog,
    history: History,
    turns: Vec<Turn>,
    lessons: Vec<Lesson>,
    last_said: Option<String>,
    /// A sentence overheard that has not proved to be for Axel yet.
    unconfirmed: Option<String>,
}

impl<D: Desktop, G: Guide + Screen, S: Speaker, M: Model> Assistant<D, G, S, M> {
    pub fn new(mut desktop: D, guide: G, speaker: S, model: M) -> Self {
        let mut catalog = Catalog::default();
        catalog.set_installed(desktop.installed());
        Self {
            desktop,
            guide,
            speaker,
            model,
            catalog,
            history: History::default(),
            turns: Vec::new(),
            lessons: lesson::built_in(),
            last_said: None,
            unconfirmed: None,
        }
    }

    /// Where to write what is said.
    pub fn keep(&mut self, history: History) {
        self.history = history;
    }

    /// Called when the person changes the settings.
    pub fn configure(&mut self, model: M, history: History) {
        self.model = model;
        self.history = history;
    }

    /// Whether a sentence is meant for Axel. Used to ignore background talk:
    /// a television must not make Axel act or spend the person's AI credit.
    pub fn understands(&self, input: &str) -> bool {
        match command::parse(input, &self.catalog) {
            Command::Unknown => self.find_lesson(input).is_some() || self.asks_axel(input),
            Command::Lesson(phrase) => self.find_lesson(&phrase).is_some() || self.asks_axel(input),
            Command::Missing(name) => name.split_whitespace().count() <= 3 || self.asks_axel(input),
            _ => true,
        }
    }

    /// With a model any sentence may be a request; it decides. Without one
    /// only clear requests count.
    fn asks_axel(&self, input: &str) -> bool {
        needs_ai(input) || (self.model.ready() && input.split_whitespace().count() >= 2)
    }

    fn find_lesson(&self, phrase: &str) -> Option<usize> {
        self.lessons.iter().position(|l| l.matches(phrase))
    }

    pub fn greet(&mut self) {
        self.say(msg::GREETING);
    }

    /// A sentence from the always open microphone. Unless it is clearly for
    /// Axel, nothing is said or recorded until the model confirms it is.
    pub fn overheard(&mut self, input: &str) -> Flow {
        let local = match command::parse(input, &self.catalog) {
            Command::Unknown => self.find_lesson(input).is_some(),
            Command::Lesson(phrase) => self.find_lesson(&phrase).is_some(),
            _ => true,
        };
        if local || needs_ai(input) || addressed(input) || !self.model.ready() {
            return self.handle(input);
        }
        self.unconfirmed = Some(input.to_owned());
        self.think(input);
        self.unconfirmed = None;
        Flow::Continue
    }

    fn remember(&mut self, input: &str) {
        self.history.add(false, input);
        self.turns.push(Turn::person(input));
    }

    pub fn handle(&mut self, input: &str) -> Flow {
        self.remember(input);
        match command::parse(input, &self.catalog) {
            Command::Open(app) => self.open(&app),
            Command::Teach(app) => self.teach(&app),
            Command::Missing(name) => self.missing(input, &name),
            Command::Search(query) => self.search(&query),
            Command::Show(name) => {
                self.say(&msg::point_at(&name));
                self.click(&[name], Place::Window);
            }
            Command::Lesson(phrase) => self.lesson(&phrase, input),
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
            Command::Unknown => self.lesson(input, input),
        }
        Flow::Continue
    }

    fn say(&mut self, text: &str) {
        self.last_said = Some(text.to_owned());
        self.history.add(true, text);
        self.turns.push(Turn::axel(text));
        if self.turns.len() > REMEMBERED * 2 {
            self.turns.drain(..REMEMBERED);
        }
        self.speaker.say(text);
    }

    /// It may have been installed since Axel started.
    fn missing(&mut self, input: &str, name: &str) {
        self.catalog.set_installed(self.desktop.installed());
        if let Some(app) = self.catalog.find(name).cloned() {
            self.open(&app);
        } else if self.find_lesson(input).is_some() || self.model.ready() {
            self.lesson(input, input);
        } else {
            self.say(&msg::not_installed(name));
        }
    }

    fn open(&mut self, app: &App) {
        self.say(&msg::opening(&app.name));
        if !self.desktop.open(&app.target) {
            self.say(&msg::could_not_open(&app.name));
        }
    }

    /// Teaches to open a program, checking on screen how each step went.
    fn teach(&mut self, app: &App) {
        let name = [app.name.clone()];
        if self.desktop.wait_open(app, Duration::ZERO) == GuideOutcome::Clicked {
            self.say(&msg::already_open(&app.name));
            self.click(&name, Place::Taskbar);
            return;
        }

        self.say(msg::PRESS_START);
        let start = ["Inicio".to_owned(), "Start".to_owned()];
        if !self.click(&start, Place::Taskbar) {
            return;
        }

        // Nothing can be drawn over the Start menu, so say it and watch.
        self.say(&msg::open_from_start(&app.name));
        match self.desktop.wait_open(app, OPENING) {
            GuideOutcome::Clicked => {}
            GuideOutcome::Cancelled => return self.say(msg::CANCELLED),
            _ => return self.say(&msg::did_not_open(&app.name)),
        }
        self.say(&msg::is_open(&app.name));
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

    fn lesson(&mut self, phrase: &str, input: &str) {
        match self.find_lesson(phrase) {
            Some(index) => {
                // Borrow the lesson list apart from `self` while running it.
                let lessons = std::mem::take(&mut self.lessons);
                if let Some(lesson) = lessons.get(index) {
                    self.run(lesson);
                }
                self.lessons = lessons;
            }
            None if self.model.ready() => self.think(input),
            None if needs_ai(input) => self.say(msg::NEEDS_AI),
            None => self.say(msg::UNKNOWN),
        }
    }

    /// Asks the model and does what it says, one step at a time.
    fn think(&mut self, goal: &str) {
        let mut turns = self.turns.clone();
        if self.unconfirmed.is_some() {
            turns.push(Turn::person(goal));
        } else {
            self.say(msg::THINKING);
        }
        for _ in 0..MOST_STEPS {
            let buttons = self.guide.visible_buttons();
            let system = brain::instructions(self.catalog.names(), &buttons);
            let reply = match self.model.complete(&system, &turns) {
                Ok(reply) => reply,
                // A television must not make Axel complain about the internet.
                Err(_) if self.unconfirmed.is_some() => return,
                Err(_) => return self.say(msg::AI_FAILED),
            };
            let action = brain::read(&reply);
            if action == Action::Ignore {
                return;
            }
            if let Some(input) = self.unconfirmed.take() {
                self.remember(&input);
            }
            match action {
                Action::Open { app } | Action::Teach { app }
                    if self.catalog.find(&app).is_none() =>
                {
                    return self.say(&msg::not_installed(&app));
                }
                Action::Ignore => return,
                Action::Open { app } => {
                    if let Some(app) = self.catalog.find(&app).cloned() {
                        self.open(&app);
                    }
                    return;
                }
                Action::Teach { app } => {
                    if let Some(app) = self.catalog.find(&app).cloned() {
                        self.teach(&app);
                    }
                    return;
                }
                Action::Search { query } => return self.search(&query),
                Action::Answer { text } => return self.say(&text),
                Action::Done { say } => return self.say(&say),
                Action::Click { say, button } => {
                    self.say(&say);
                    if !self.click(std::slice::from_ref(&button), Place::Window) {
                        return;
                    }
                    turns.push(Turn::axel(reply));
                    turns.push(Turn::person(format!(
                        "Ya hice clic en \"{button}\". ¿Qué sigue para: {goal}?"
                    )));
                }
            }
        }
        self.say(msg::AI_GAVE_UP);
    }

    fn search(&mut self, query: &str) {
        self.say(&msg::searching(query));
        if !self.desktop.open(&command::search_url(query)) {
            self.say(&msg::could_not_open("el navegador"));
        }
    }

    /// Runs the steps in order and stops at the first one that does not work out.
    fn run(&mut self, lesson: &Lesson) {
        for step in &lesson.steps {
            self.say(&step.say);
            let open = step.open.as_deref().and_then(|id| self.catalog.by_id(id));
            if let Some(app) = open.cloned() {
                if !self.desktop.open(&app.target) {
                    self.say(&msg::could_not_open(&app.name));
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
        let problem = match self.guide.point_and_wait(names, place, SEARCH) {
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

/// Whether the person called Axel by name or asked for help outright.
fn addressed(input: &str) -> bool {
    let said = normalize(input);
    said.split(|c: char| !c.is_alphanumeric())
        .any(|w| matches!(w, "axel" | "aksel" | "acsel" | "axl"))
        || ["como hago", "enseñame", "ayudame a"]
            .iter()
            .any(|start| said.starts_with(start))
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
        installed: Vec<(String, String)>,
        /// Answers of `wait_open`, in order; `true` once they run out.
        on_screen: Vec<bool>,
    }
    impl Desktop for FakeDesktop {
        fn open(&mut self, target: &str) -> bool {
            self.opened.push(target.to_owned());
            true
        }
        fn installed(&mut self) -> Vec<(String, String)> {
            self.installed.clone()
        }
        fn wait_open(&mut self, _: &App, _: Duration) -> GuideOutcome {
            if self.on_screen.is_empty() || self.on_screen.remove(0) {
                GuideOutcome::Clicked
            } else {
                GuideOutcome::TimedOut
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

    impl Screen for FakeGuide {
        fn visible_buttons(&mut self) -> Vec<String> {
            vec!["Insertar".into()]
        }
    }

    /// Answers with the given replies in order; not set up when empty.
    #[derive(Default)]
    struct FakeModel {
        replies: Vec<&'static str>,
        asked: Vec<String>,
    }
    impl Model for FakeModel {
        fn ready(&self) -> bool {
            !self.replies.is_empty() || !self.asked.is_empty()
        }
        fn complete(&mut self, system: &str, turns: &[Turn]) -> Result<String, String> {
            self.asked
                .push(format!("{system}|{}", turns.last().map_or("", |t| &t.text)));
            if self.replies.is_empty() {
                return Err("sin red".into());
            }
            Ok(self.replies.remove(0).to_owned())
        }
    }

    #[derive(Default)]
    struct FakeSpeaker(Vec<String>);
    impl Speaker for FakeSpeaker {
        fn say(&mut self, text: &str) {
            self.0.push(text.to_owned());
        }
    }

    type Fake = Assistant<FakeDesktop, FakeGuide, FakeSpeaker, FakeModel>;

    fn assistant(outcome: GuideOutcome) -> Fake {
        let guide = FakeGuide {
            outcomes: vec![outcome],
            asked: Vec::new(),
        };
        Assistant::new(
            FakeDesktop::default(),
            guide,
            FakeSpeaker::default(),
            FakeModel::default(),
        )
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
        // The Start button, then the blank document; nothing inside the menu.
        assert_eq!(a.guide.asked, [Place::Taskbar, Place::Window]);
        assert!(a.speaker.0.contains(&msg::is_open("Word")));
    }

    #[test]
    fn teaching_says_how_to_find_the_program_in_the_start_menu() {
        let mut a = assistant(GuideOutcome::Clicked);
        a.desktop.on_screen = vec![false, true];
        a.handle("quiero abrir paint");
        assert!(a.speaker.0.contains(&msg::open_from_start("Paint")));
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

    fn with_model(replies: &[&'static str]) -> Fake {
        let mut a = assistant(GuideOutcome::Clicked);
        a.model.replies = replies.to_vec();
        a
    }

    #[test]
    fn any_installed_program_can_be_opened() {
        let mut a = assistant(GuideOutcome::Clicked);
        a.desktop.installed = vec![("Spotify".into(), "shell:AppsFolder\\spotify".into())];
        a.handle("abre spotify");
        assert_eq!(a.desktop.opened, ["shell:AppsFolder\\spotify"]);
        a.handle("abre zoom");
        assert_eq!(a.speaker.0.last(), Some(&msg::not_installed("zoom")));
    }

    #[test]
    fn the_model_guides_a_task_step_by_step() {
        let mut a = with_model(&[
            r#"{"action":"click","say":"Haga clic en Insertar.","button":"Insertar"}"#,
            r#"{"action":"done","say":"Listo."}"#,
        ]);
        a.handle("hazme un recibo");
        assert_eq!(
            a.speaker.0,
            [msg::THINKING, "Haga clic en Insertar.", "Listo."]
        );
        assert!(a.model.asked[0].contains("Insertar"));
        assert!(a.model.asked[1].ends_with("hazme un recibo?"));
    }

    #[test]
    fn the_model_cannot_open_what_is_not_installed() {
        let mut a = with_model(&[r#"{"action":"open","app":"cmd /c borrar"}"#]);
        a.handle("haz algo raro");
        assert!(a.desktop.opened.is_empty());
    }

    #[test]
    fn a_broken_connection_is_admitted() {
        let mut a = with_model(&["x"]);
        a.model.replies.clear();
        a.model.asked.push(String::new());
        a.handle("cuál es la capital de Perú");
        assert_eq!(a.speaker.0.last().map(String::as_str), Some(msg::AI_FAILED));
    }

    #[test]
    fn overheard_talk_leaves_no_trace_when_the_model_ignores_it() {
        let mut a = with_model(&[r#"{"action":"ignore"}"#]);
        a.overheard("mañana va a llover en todo el país");
        assert!(a.speaker.0.is_empty());
        assert!(a.turns.is_empty());
    }

    #[test]
    fn overheard_requests_are_answered_without_announcing_the_wait() {
        let mut a = with_model(&[r#"{"action":"answer","text":"Son las tres."}"#]);
        a.overheard("me dices qué hora es");
        assert_eq!(a.speaker.0, ["Son las tres."]);
        assert_eq!(a.turns.len(), 2);
    }

    #[test]
    fn without_a_model_only_clear_requests_count() {
        let a = assistant(GuideOutcome::Clicked);
        assert!(!a.understands("cómo estás mi amor"));
        assert!(!a.understands("abre los ojos y mira bien esto"));
    }
}
