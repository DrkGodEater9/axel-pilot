//! Text rehearsal of the conversation for development outside Windows.

use std::io::{self, BufRead, Write};

use axel_core::assistant::{Assistant, Flow};
use axel_core::ports::{Desktop, Guide, Speaker};

pub fn run<D: Desktop, G: Guide, S: Speaker>(assistant: &mut Assistant<D, G, S>) {
    assistant.greet();
    let mut lines = io::stdin().lock().lines();
    loop {
        print!("\nUsted: ");
        // A failed flush only delays the prompt.
        let _ = io::stdout().flush();
        let Some(Ok(line)) = lines.next() else { break };
        if line.trim().is_empty() {
            continue;
        }
        if assistant.handle(&line) == Flow::Quit {
            break;
        }
    }
}
