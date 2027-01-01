//! Cuts the microphone into sentences, ready to send to a speech service.

use crate::gate::SilenceGate;

/// A longer stretch is sent in pieces, so a noisy room cannot hold it forever.
const LONGEST_SECONDS: usize = 15;
/// Shorter loud moments are coughs and door bangs.
const LEAST_VOICE_SECONDS: f32 = 0.3;
const VOICE_LOUDNESS: f32 = 150.0;

pub struct Sentences {
    rate: u32,
    gate: SilenceGate,
    clip: Vec<i16>,
    voiced: usize,
}

impl Sentences {
    pub fn new(rate: u32) -> Self {
        Self {
            rate,
            gate: SilenceGate::new(rate),
            clip: Vec::new(),
            voiced: 0,
        }
    }

    /// Whether the person is in the middle of saying something.
    pub fn mid_sentence(&self) -> bool {
        !self.clip.is_empty()
    }

    /// Returns a whole sentence once the person stops talking.
    pub fn push(&mut self, chunk: Vec<i16>) -> Option<Vec<i16>> {
        for samples in self.gate.push(chunk) {
            let power: f32 = samples.iter().map(|&s| f32::from(s) * f32::from(s)).sum();
            if (power / samples.len().max(1) as f32).sqrt() >= VOICE_LOUDNESS {
                self.voiced += samples.len();
            }
            self.clip.extend(samples);
        }
        let over = self.gate.take_closed();
        if !over && self.clip.len() < LONGEST_SECONDS * self.rate as usize {
            return None;
        }
        let clip = std::mem::take(&mut self.clip);
        let voiced = std::mem::take(&mut self.voiced);
        (voiced as f32 >= LEAST_VOICE_SECONDS * self.rate as f32).then_some(clip)
    }
}

/// A 16-bit mono WAV file.
pub fn wav(samples: &[i16], rate: u32) -> Vec<u8> {
    let size = u32::try_from(samples.len() * 2).unwrap_or(u32::MAX - 36);
    let mut file = Vec::with_capacity(44 + samples.len() * 2);
    file.extend_from_slice(b"RIFF");
    file.extend_from_slice(&(size + 36).to_le_bytes());
    file.extend_from_slice(b"WAVEfmt ");
    file.extend_from_slice(&16u32.to_le_bytes());
    file.extend_from_slice(&1u16.to_le_bytes());
    file.extend_from_slice(&1u16.to_le_bytes());
    file.extend_from_slice(&rate.to_le_bytes());
    file.extend_from_slice(&(rate * 2).to_le_bytes());
    file.extend_from_slice(&2u16.to_le_bytes());
    file.extend_from_slice(&16u16.to_le_bytes());
    file.extend_from_slice(b"data");
    file.extend_from_slice(&size.to_le_bytes());
    for sample in samples {
        file.extend_from_slice(&sample.to_le_bytes());
    }
    file
}

#[cfg(test)]
mod tests {
    use super::*;

    fn feed(s: &mut Sentences, level: i16, tenths: usize) -> Vec<Vec<i16>> {
        (0..tenths)
            .filter_map(|_| s.push(vec![level; 1600]))
            .collect()
    }

    #[test]
    fn a_sentence_comes_out_when_the_person_stops() {
        let mut s = Sentences::new(16_000);
        assert!(feed(&mut s, 10, 20).is_empty());
        assert!(feed(&mut s, 3000, 10).is_empty());
        let out = feed(&mut s, 10, 30);
        assert_eq!(out.len(), 1);
        assert!(out[0].len() >= 16_000);
    }

    #[test]
    fn a_bang_is_not_a_sentence() {
        let mut s = Sentences::new(16_000);
        feed(&mut s, 10, 20);
        feed(&mut s, 9000, 1);
        assert!(feed(&mut s, 10, 30).is_empty());
    }

    #[test]
    fn wav_has_its_header() {
        let file = wav(&[1, -1], 16_000);
        assert_eq!(file.len(), 48);
        assert_eq!(&file[..4], b"RIFF");
    }
}
