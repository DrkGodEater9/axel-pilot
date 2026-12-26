//! Entry point: the window on Windows, a text rehearsal elsewhere.

// No console window when opened with a double click.
#![cfg_attr(windows, windows_subsystem = "windows")]

#[cfg(not(windows))]
mod console;
#[cfg(not(windows))]
mod dry_run;

#[cfg(windows)]
fn main() -> Result<(), String> {
    axel_windows::run()
}

#[cfg(not(windows))]
fn main() {
    use axel_core::assistant::Assistant;

    println!("Modo de prueba: sin Windows solo se muestran las acciones.");
    use dry_run::DryRun;
    let mut assistant = Assistant::new(DryRun, DryRun, DryRun, DryRun);
    console::run(&mut assistant);
}
