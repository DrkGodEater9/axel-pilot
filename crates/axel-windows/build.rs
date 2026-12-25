use std::path::PathBuf;

/// Tells the linker where `libvosk.lib` is (see `scripts/setup.ps1`).
fn main() {
    let default = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../vendor/vosk");
    let directory = std::env::var_os("VOSK_LIB_DIR").map_or(default, PathBuf::from);
    println!("cargo:rerun-if-env-changed=VOSK_LIB_DIR");
    println!("cargo:rustc-link-search=native={}", directory.display());
}
