//! Stand-ins that only print, to try the conversation on other systems.

use axel_core::ports::{Desktop, Guide, GuideOutcome, Place, Speaker};

pub struct DryRun;

impl Desktop for DryRun {
    fn open(&mut self, target: &str) -> bool {
        println!("[abriría {target}]");
        true
    }
}

impl Guide for DryRun {
    fn point_and_wait(&mut self, names: &[String], place: Place) -> GuideOutcome {
        println!("[señalaría {names:?} en {place:?}]");
        GuideOutcome::Clicked
    }
}

impl Speaker for DryRun {
    fn say(&mut self, text: &str) {
        println!("Axel: {text}");
    }
}
