//! Stand-ins that only print, to try the conversation on other systems.

use std::time::Duration;

use axel_core::brain::Turn;
use axel_core::catalog::App;
use axel_core::ports::{Desktop, Guide, GuideOutcome, Model, Place, Screen, Speaker};

pub struct DryRun;

impl Desktop for DryRun {
    fn open(&mut self, target: &str) -> bool {
        println!("[abriría {target}]");
        true
    }

    fn installed(&mut self) -> Vec<(String, String)> {
        Vec::new()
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

impl Screen for DryRun {
    fn visible_buttons(&mut self) -> Vec<String> {
        Vec::new()
    }
}

impl Model for DryRun {
    fn ready(&self) -> bool {
        false
    }

    fn complete(&mut self, _: &str, _: &[Turn]) -> Result<String, String> {
        Err("sin inteligencia artificial".into())
    }
}
