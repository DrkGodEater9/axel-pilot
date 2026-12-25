//! Measures what speech recognition costs. Run from the repository root:
//! `cargo run --release -p axel-windows --example bench -- vendor/model speech.wav`

#[cfg(not(windows))]
fn main() {}

#[cfg(windows)]
fn main() -> Result<(), String> {
    use std::time::Instant;

    use axel_core::gate::SilenceGate;
    use vosk::{Model, Recognizer};

    const RATE: usize = 16_000;

    let mut args = std::env::args().skip(1);
    let model_dir = args.next().ok_or("falta la carpeta del modelo")?;
    let wav = std::fs::read(args.next().ok_or("falta el audio")?).map_err(|e| e.to_string())?;
    let start = wav
        .windows(4)
        .position(|w| w == b"data")
        .ok_or("no es un WAV")?
        + 8;
    let speech: Vec<i16> = wav[start..]
        .as_chunks::<2>()
        .0
        .iter()
        .map(|&b| i16::from_le_bytes(b))
        .collect();
    // A quiet room: faint hiss.
    let quiet: Vec<i16> = (0..RATE * 60)
        .map(|i| (i * 7919 % 41) as i16 - 20)
        .collect();

    let loading = Instant::now();
    let model = Model::new(&model_dir).ok_or("no pude cargar el modelo")?;
    println!("model load: {:.2} s", loading.elapsed().as_secs_f32());
    let memory = format!("(Get-Process -Id {}).WorkingSet64", std::process::id());
    let output = std::process::Command::new("powershell")
        .args(["-NoProfile", "-Command", &memory])
        .output()
        .map_err(|e| e.to_string())?;
    let bytes: u64 = String::from_utf8_lossy(&output.stdout)
        .trim()
        .parse()
        .unwrap_or(0);
    println!("memory with model: {} MB", bytes / 1_048_576);

    for (name, audio) in [("quiet room", &quiet), ("speech", &speech)] {
        for gated in [false, true] {
            let mut recognizer =
                Recognizer::new(&model, RATE as f32).ok_or("sin reconocimiento")?;
            let mut gate = SilenceGate::new(RATE as u32);
            let started = Instant::now();
            for chunk in audio.chunks(RATE / 100) {
                let pieces = if gated {
                    gate.push(chunk.to_vec())
                } else {
                    vec![chunk.to_vec()]
                };
                for piece in pieces {
                    recognizer
                        .accept_waveform(&piece)
                        .map_err(|e| e.to_string())?;
                }
            }
            let used = started.elapsed().as_secs_f32();
            let length = audio.len() as f32 / RATE as f32;
            println!(
                "{name}, gate {gated}: {used:.2} s of work for {length:.0} s of audio ({:.1} %)",
                100.0 * used / length
            );
        }
    }
    Ok(())
}
