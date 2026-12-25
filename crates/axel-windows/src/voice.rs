//! Offline speech recognition: microphone (cpal) into Vosk.

use std::path::Path;
use std::sync::mpsc::{channel, Sender};
use std::thread;

use axel_core::gate::SilenceGate;

use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{SampleFormat, SizedSample, Stream, StreamConfig};
use vosk::{DecodingState, Model, Recognizer};

/// Keeps the microphone open while it lives.
pub struct Listener {
    _stream: Stream,
}

impl Listener {
    /// Calls `on_sentence` from a background thread after each pause in speech.
    pub fn start(
        model_dir: &Path,
        on_sentence: impl Fn(String) + Send + 'static,
    ) -> Result<Self, String> {
        let path = model_dir.to_str().ok_or("ruta del modelo no válida")?;
        if !model_dir.is_dir() {
            return Err("falta la carpeta del modelo de voz".into());
        }
        let device = cpal::default_host()
            .default_input_device()
            .ok_or("no hay micrófono")?;
        let supported = device.default_input_config().map_err(|e| e.to_string())?;
        let rate = supported.sample_rate();
        let model = Model::new(path).ok_or("no pude cargar el modelo de voz")?;
        let mut recognizer =
            Recognizer::new(&model, rate as f32).ok_or("no pude preparar el reconocimiento")?;

        // Recognition runs apart so the audio callback never blocks.
        let (sender, receiver) = channel::<Vec<i16>>();
        thread::spawn(move || {
            // The model must live as long as the recognizer.
            let _model = model;
            let mut gate = SilenceGate::new(rate);
            for chunk in receiver {
                for samples in gate.push(chunk) {
                    let state = recognizer.accept_waveform(&samples);
                    if !matches!(state, Ok(DecodingState::Finalized)) {
                        continue;
                    }
                    if let Some(result) = recognizer.result().single() {
                        if !result.text.is_empty() {
                            on_sentence(result.text.to_owned());
                        }
                    }
                }
                // No more audio is coming: collect what is still pending.
                if gate.take_closed() {
                    if let Some(result) = recognizer.final_result().single() {
                        if !result.text.is_empty() {
                            on_sentence(result.text.to_owned());
                        }
                    }
                }
            }
        });

        let config = supported.config();
        let stream = match supported.sample_format() {
            SampleFormat::F32 => capture(&device, config, sender, |s: f32| {
                (s.clamp(-1.0, 1.0) * f32::from(i16::MAX)) as i16
            }),
            SampleFormat::I16 => capture(&device, config, sender, |s: i16| s),
            _ => return Err("formato de micrófono no compatible".into()),
        }?;
        stream.play().map_err(|e| e.to_string())?;
        Ok(Self { _stream: stream })
    }
}

/// Keeps only the first channel and converts it to 16-bit samples.
fn capture<T: SizedSample + Send + 'static>(
    device: &cpal::Device,
    config: StreamConfig,
    sender: Sender<Vec<i16>>,
    convert: fn(T) -> i16,
) -> Result<Stream, String> {
    let channels = usize::from(config.channels.max(1));
    device
        .build_input_stream(
            config,
            move |data: &[T], _: &cpal::InputCallbackInfo| {
                let mono = data.iter().step_by(channels).map(|&s| convert(s)).collect();
                // The receiver only goes away when the program is closing.
                let _ = sender.send(mono);
            },
            |error| eprintln!("micrófono: {error}"),
            None,
        )
        .map_err(|e| e.to_string())
}
