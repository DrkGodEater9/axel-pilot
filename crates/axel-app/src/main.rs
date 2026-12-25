//! Wires the assistant to the platform and reads commands.

mod console;
#[cfg(not(windows))]
mod dry_run;

#[cfg(windows)]
fn main() {
    use axel_core::assistant::Assistant;
    use axel_windows::{WinDesktop, WinGuide, WinSpeaker};

    axel_windows::enable_high_dpi();
    // The guide goes first: it initializes COM, which the voice also needs.
    let guide = match WinGuide::new() {
        Ok(guide) => guide,
        Err(error) => {
            eprintln!("No pude iniciar la accesibilidad de Windows: {error}");
            return;
        }
    };
    let mut assistant = Assistant::new(WinDesktop, guide, WinSpeaker::new());
    console::run(&mut assistant, |a| a.guide_mut().remember_own_window());
}

#[cfg(not(windows))]
fn main() {
    use axel_core::assistant::Assistant;

    println!("Modo de prueba: sin Windows solo se muestran las acciones.");
    let mut assistant = Assistant::new(dry_run::DryRun, dry_run::DryRun, dry_run::DryRun);
    console::run(&mut assistant, |_| {});
}
