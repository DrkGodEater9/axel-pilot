//! Puts the window, the microphone and the assistant together.

use std::path::Path;
use std::sync::atomic::Ordering;
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::Arc;
use std::thread;

use axel_core::assistant::{Assistant, Flow};
use axel_core::command;

use crate::finder::WinGuide;
use crate::launcher::WinDesktop;
use crate::signals::Signals;
use crate::speaker::WinSpeaker;
use crate::voice::Listener;
use crate::window::{Input, Ui, Window};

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
fn listen(sender: Sender<Input>, ui: Arc<Ui>, signals: Arc<Signals>) {
    let heard = ui.clone();
    let listener = Listener::start(Path::new("model"), move |text| {
        if command::is_stop(&text) {
            signals.cancel.store(true, Ordering::Relaxed);
        } else if !signals.is_deaf() {
            heard.show_heard(&text);
            // The assistant thread only ends when the program does.
            let _ = sender.send(Input { text, spoken: true });
        }
    });
    match listener {
        Ok(_listener) => {
            ui.show_status("Le escucho");
            ui.set_listening();
            // The microphone stays open while this thread lives.
            loop {
                thread::park();
            }
        }
        Err(error) => ui.show_status(&format!("Sin voz ({error}). Escriba abajo.")),
    }
}

/// The assistant has its own thread so the window never freezes.
fn assist(inputs: Receiver<Input>, ui: Arc<Ui>, signals: Arc<Signals>) {
    let mut guide = match WinGuide::new(signals.clone()) {
        Ok(guide) => guide,
        Err(error) => {
            ui.show_said(&format!("No pude iniciar la accesibilidad: {error}"));
            return;
        }
    };
    guide.set_own_window(ui.window());
    let speaker = WinSpeaker::new(ui.clone(), signals.clone());
    let mut assistant = Assistant::new(
        WinDesktop {
            signals: signals.clone(),
        },
        guide,
        speaker,
    );
    assistant.greet();

    while let Ok(input) = inputs.recv() {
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
        if assistant.handle(&input.text) == Flow::Quit {
            // Dropping the assistant lets the goodbye be spoken first.
            drop(assistant);
            ui.close();
            return;
        }
        // Discard what was heard while busy; keep what was typed.
        let typed: Vec<Input> = inputs.try_iter().filter(|i| !i.spoken).collect();
        for late in typed {
            if assistant.handle(&late.text) == Flow::Quit {
                drop(assistant);
                ui.close();
                return;
            }
        }
    }
}
