//! Stand-ins that only print, to try the conversation on other systems.

use std::time::Duration;

use axel_core::catalog::App;
use axel_core::ports::{Desktop, Guide, GuideOutcome, Place, Speaker};

pub struct DryRun;

impl Desktop for DryRun {
    fn open(&mut self, target: &str) -> bool {
        println!("[abriría {target}]");
        true
    }

    fn wait_open(&mut self, _: &App, _: Duration) -> GuideOutcome {
        GuideOutcome::TimedOut
    }
}

impl Guide for DryRun {
    fn point_and_wait(&mut self, names: &[String], place: Place, _: Duration) -> GuideOutcome {
        println!("[señalaría {names:?} en {place:?}]");
        GuideOutcome::Clicked
    }
}

impl Speaker for DryRun {
    fn say(&mut self, text: &str) {
        println!("Axel: {text}");
    }
}
