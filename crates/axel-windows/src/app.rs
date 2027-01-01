//! Puts the window, the microphone and the assistant together.

use std::collections::VecDeque;
use std::path::Path;
use std::sync::atomic::Ordering;
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::Arc;
use std::thread;

use axel_ai::Client;
use axel_core::assistant::{Assistant, Flow};
use axel_core::catalog::Catalog;
use axel_core::command::{self, Command};
use axel_core::history::History;
use axel_core::settings::Settings;

use crate::finder::WinGuide;
use crate::launcher::WinDesktop;
use crate::signals::Signals;
use crate::speaker::WinSpeaker;
use crate::store;
use crate::voice;
use crate::window::{Input, Message, Ui, Window};

/// Runs AxelPilot until the window is closed.
pub fn run() -> Result<(), String> {
    crate::enable_high_dpi();
    // The speech library cannot read paths with accents (C:\Users\Jos\u{e9}), so the
    // model is opened by a relative name from the program's folder.
    if let Some(folder) = std::env::current_exe()
        .ok()
        .as_deref()
        .and_then(Path::parent)
    {
        // If this fails, loading the model reports it.
        let _ = std::env::set_current_dir(folder);
    }
    let signals = Arc::new(Signals::default());
    let (sender, receiver) = channel();
    let window = Window::create(sender.clone(), signals.clone())?;
    let ui = window.ui();

    signals.use_voice(store::load());
    {
        let (ui, signals) = (ui.clone(), signals.clone());
        // Not joined: it ends with the process.
        thread::spawn(move || assist(receiver, ui, signals));
    }

    // Loading the speech model takes seconds on a slow disk, so it happens
    // apart and the window shows up at once.
    ui.show_status("Preparando la voz...");
    let voice_ui = ui.clone();
    thread::spawn(move || listen(sender, voice_ui, signals));

    window.run();
    Ok(())
}

/// Listening starts on its own; if it fails, typing still works.
fn listen(sender: Sender<Message>, ui: Arc<Ui>, signals: Arc<Signals>) {
    let ready = || {
        ui.show_status("Le escucho");
        ui.set_listening();
    };
    let heard = |text: String, cancelled: bool| {
        if signals.configuring.load(Ordering::Relaxed) || signals.is_own_voice(&text, cancelled) {
            return;
        }
        // The person is talking: Axel stops to listen.
        signals.hush.store(true, Ordering::Relaxed);
        if command::is_stop(&text) {
            signals.cancel.store(true, Ordering::Relaxed);
            return;
        }
        // A new order replaces the step Axel was waiting on.
        if signals.busy.load(Ordering::Relaxed) && is_order(&text) {
            signals.cancel.store(true, Ordering::Relaxed);
        }
        ui.show_heard(&text);
        // The assistant thread only ends when the program does.
        let _ = sender.send(Message::Input(Input { text, spoken: true }));
    };
    if let Err(error) = voice::listen(Path::new("model"), &signals, ready, heard) {
        ui.show_status(&format!("Sin voz ({error}). Escriba abajo."));
    }
}

/// Clearly asking Axel to do something else, not just talk in the room.
fn is_order(text: &str) -> bool {
    text.to_lowercase().contains("axel")
        || matches!(
            command::parse(text, &Catalog::default()),
            Command::Open(_) | Command::Teach(_) | Command::Search(_) | Command::Show(_)
        )
}

/// The AI connection and where to write what is said.
fn services(settings: Settings) -> (Client, History) {
    let history = if settings.keep_history {
        store::history()
    } else {
        History::default()
    };
    (Client::new(settings), history)
}

/// The assistant has its own thread so the window never freezes.
fn assist(messages: Receiver<Message>, ui: Arc<Ui>, signals: Arc<Signals>) {
    let mut guide = match WinGuide::new(signals.clone()) {
        Ok(guide) => guide,
        Err(error) => {
            ui.show_said(&format!("No pude iniciar la accesibilidad: {error}"));
            return;
        }
    };
    guide.set_own_window(ui.window());
    let speaker = WinSpeaker::new(ui.clone(), signals.clone());
    store::history().trim();
    let (model, history) = services(store::load());
    let desktop = WinDesktop {
        signals: signals.clone(),
    };
    let mut assistant = Assistant::new(desktop, guide, speaker, model);
    assistant.keep(history);
    assistant.greet();

    let mut waiting = VecDeque::new();
    loop {
        let message = match waiting.pop_front() {
            Some(message) => message,
            None => match messages.recv() {
                Ok(message) => message,
                Err(_) => return,
            },
        };
        let input = match message {
            Message::Configure(settings) => {
                let (model, history) = services(settings);
                assistant.configure(model, history);
                continue;
            }
            Message::Input(input) => input,
        };
        let understood = assistant.understands(&input.text);
        // Background talk and the television must not make Axel answer.
        if input.spoken && !understood {
            continue;
        }
        if understood {
            ui.go_to_corner();
        }
        signals.cancel.store(false, Ordering::Relaxed);
        signals.interrupt.store(true, Ordering::Relaxed);
        signals.busy.store(true, Ordering::Relaxed);
        let flow = if input.spoken {
            assistant.overheard(&input.text)
        } else {
            assistant.handle(&input.text)
        };
        signals.busy.store(false, Ordering::Relaxed);
        if flow == Flow::Quit {
            // Dropping the assistant lets the goodbye be spoken first.
            drop(assistant);
            ui.close();
            return;
        }
        // Keep everything typed, and only the last thing said while busy.
        let mut last_said = None;
        for message in messages.try_iter() {
            match message {
                Message::Input(input) if input.spoken => last_said = Some(input),
                other => waiting.push_back(other),
            }
        }
        waiting.extend(last_said.map(Message::Input));
    }
}
