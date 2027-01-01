//! Microphone into text: with the person's AI service when it offers speech
//! recognition, otherwise (or without internet) with Vosk on this PC.

use std::path::Path;
use std::sync::mpsc::{channel, Sender};
use std::time::Duration;

use axel_core::audio::{wav, Sentences};
use axel_core::gate::SilenceGate;

use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{SampleFormat, SizedSample, Stream, StreamConfig};
use vosk::{DecodingState, Model, Recognizer};

use crate::aec;
use crate::signals::Signals;

/// A working microphone sends audio all the time.
const SILENT: Duration = Duration::from_secs(10);

/// Recognition on this PC. Loaded only when needed: it takes most of the memory.
struct Local {
    recognizer: Recognizer,
    gate: SilenceGate,
    // Declared last: it must outlive the recognizer.
    _model: Model,
}

impl Local {
    fn load(model_dir: &Path, rate: u32) -> Result<Self, String> {
        let path = model_dir.to_str().ok_or("ruta del modelo no válida")?;
        if !model_dir.is_dir() {
            return Err("falta la carpeta del modelo de voz".into());
        }
        let model = Model::new(path).ok_or("no pude cargar el modelo de voz")?;
        let recognizer =
            Recognizer::new(&model, rate as f32).ok_or("no pude preparar el reconocimiento")?;
        Ok(Self {
            recognizer,
            gate: SilenceGate::new(rate),
            _model: model,
        })
    }

    fn mid_sentence(&mut self) -> bool {
        !self.recognizer.partial_result().partial.is_empty()
    }

    fn push(&mut self, chunk: Vec<i16>, on_sentence: &dyn Fn(String)) {
        for samples in self.gate.push(chunk) {
            let state = self.recognizer.accept_waveform(&samples);
            if matches!(state, Ok(DecodingState::Finalized)) {
                if let Some(result) = self.recognizer.result().single() {
                    if !result.text.is_empty() {
                        on_sentence(result.text.to_owned());
                    }
                }
            }
        }
        // No more audio is coming: collect what is still pending.
        if self.gate.take_closed() {
            self.finish(on_sentence);
        }
    }

    fn finish(&mut self, on_sentence: &dyn Fn(String)) {
        if let Some(result) = self.recognizer.final_result().single() {
            if !result.text.is_empty() {
                on_sentence(result.text.to_owned());
            }
        }
    }
}

/// Listens until the microphone stops working. `on_sentence` also learns whether the
/// speakers' sound was removed from the microphone.
pub(crate) fn listen(
    model_dir: &Path,
    signals: &Signals,
    ready: impl FnOnce(),
    on_sentence: impl Fn(String, bool),
) -> Result<(), String> {
    let (sender, receiver) = channel::<Vec<i16>>();
    // `_stream` keeps the plain microphone open while we listen.
    let (rate, cancelled, _stream) = if aec::start(sender.clone()).is_some() {
        // Only the canceller writes now, so the channel closes if it stops.
        drop(sender);
        (aec::RATE, true, None)
    } else {
        let (rate, stream) = microphone(sender)?;
        (rate, false, Some(stream))
    };
    let heard = |text: String| on_sentence(text, cancelled);
    let mut local = None;
    if !signals.voice_settings().has_cloud_voice() {
        local = Some(Local::load(model_dir, rate)?);
    }
    ready();

    let mut sentences = Sentences::new(rate);
    // An unplugged microphone simply goes quiet. The canceller is left to
    // report its own errors: it may pause while there is nothing to cancel.
    let next = || {
        if cancelled {
            receiver.recv().ok()
        } else {
            receiver.recv_timeout(SILENT).ok()
        }
    };
    while let Some(chunk) = next() {
        let settings = signals.voice_settings();
        // In button mode nothing is processed, let alone sent, until pressed.
        if settings.button_only && !signals.attending() && !sentences.mid_sentence() {
            continue;
        }
        // Whoever started in time gets to finish the sentence.
        if signals.attending()
            && (sentences.mid_sentence() || local.as_mut().is_some_and(Local::mid_sentence))
        {
            signals.attend();
        }
        if settings.has_cloud_voice() {
            let Some(clip) = sentences.push(chunk) else {
                continue;
            };
            match axel_ai::transcribe(&settings, &wav(&clip, rate)) {
                Ok(text) => {
                    local = None;
                    if let Some(text) = text {
                        heard(text);
                    }
                }
                // No internet or no credit: understand this one on the PC.
                Err(_) => {
                    if local.is_none() {
                        local = Local::load(model_dir, rate).ok();
                    }
                    if let Some(local) = &mut local {
                        local.push(clip, &heard);
                        local.finish(&heard);
                    }
                }
            }
        } else {
            if local.is_none() {
                local = Local::load(model_dir, rate).ok();
            }
            if let Some(local) = &mut local {
                local.push(chunk, &heard);
            }
        }
    }
    Err("el micrófono se detuvo".into())
}

/// The default microphone, without echo cancellation.
fn microphone(sender: Sender<Vec<i16>>) -> Result<(u32, Stream), String> {
    let device = cpal::default_host()
        .default_input_device()
        .ok_or("no hay micrófono")?;
    let supported = device.default_input_config().map_err(|e| e.to_string())?;
    let rate = supported.sample_rate();
    let config = supported.config();
    let stream = match supported.sample_format() {
        SampleFormat::F32 => capture(&device, config, sender, |s: f32| {
            (s.clamp(-1.0, 1.0) * f32::from(i16::MAX)) as i16
        }),
        SampleFormat::I16 => capture(&device, config, sender, |s: i16| s),
        _ => return Err("formato de micrófono no compatible".into()),
    }?;
    stream.play().map_err(|e| e.to_string())?;
    Ok((rate, stream))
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
