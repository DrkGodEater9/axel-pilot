//! Keeps speech recognition asleep while the room is quiet, to spare slow PCs.

use std::collections::VecDeque;

/// Audio kept from before the sound, so the first syllable is not lost.
const PRE_ROLL_SECONDS: f32 = 0.5;
/// Quiet audio still passed on, so the recognizer notices the sentence ended.
const HANG_SECONDS: f32 = 1.5;
/// Loudness limits of the threshold, on 16-bit samples. Low on purpose:
/// wasting some work is better than not hearing a soft voice.
const LOWEST_THRESHOLD: f32 = 100.0;
const HIGHEST_THRESHOLD: f32 = 1000.0;

pub struct SilenceGate {
    rate: f32,
    noise: f32,
    open_for: f32,
    closed: bool,
    quiet: VecDeque<Vec<i16>>,
    quiet_samples: usize,
}

impl SilenceGate {
    pub fn new(sample_rate: u32) -> Self {
        Self {
            rate: sample_rate.max(1) as f32,
            noise: 40.0,
            open_for: 0.0,
            closed: false,
            quiet: VecDeque::new(),
            quiet_samples: 0,
        }
    }

    /// True once after each time the gate shuts: the sentence is over.
    pub fn take_closed(&mut self) -> bool {
        std::mem::take(&mut self.closed)
    }

    /// Returns the audio that is worth recognizing, in order.
    pub fn push(&mut self, chunk: Vec<i16>) -> Vec<Vec<i16>> {
        if chunk.is_empty() {
            return Vec::new();
        }
        let seconds = chunk.len() as f32 / self.rate;
        let power: f32 = chunk.iter().map(|&s| f32::from(s) * f32::from(s)).sum();
        let loudness = (power / chunk.len() as f32).sqrt();
        // The noise estimate drops at once and rises slowly, so a fan is
        // learned but a sentence is not.
        self.noise = loudness.min(self.noise * (1.0 + 0.3 * seconds)).max(20.0);
        let threshold = (self.noise * 2.5).clamp(LOWEST_THRESHOLD, HIGHEST_THRESHOLD);

        if loudness >= threshold {
            self.open_for = HANG_SECONDS;
            let mut out: Vec<Vec<i16>> = self.quiet.drain(..).collect();
            self.quiet_samples = 0;
            out.push(chunk);
            return out;
        }
        if self.open_for > 0.0 {
            self.open_for -= seconds;
            self.closed = self.open_for <= 0.0;
            return vec![chunk];
        }
        self.quiet_samples += chunk.len();
        self.quiet.push_back(chunk);
        while self.quiet_samples as f32 > PRE_ROLL_SECONDS * self.rate {
            let Some(old) = self.quiet.pop_front() else {
                break;
            };
            self.quiet_samples -= old.len();
        }
        Vec::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const RATE: u32 = 16_000;

    /// 100 ms of a signal with the given loudness.
    fn chunk(level: i16) -> Vec<i16> {
        (0..1600)
            .map(|i| if i % 2 == 0 { level } else { -level })
            .collect()
    }

    fn passed(gate: &mut SilenceGate, level: i16, chunks: usize) -> usize {
        (0..chunks).map(|_| gate.push(chunk(level)).len()).sum()
    }

    #[test]
    fn silence_is_not_recognized() {
        assert_eq!(passed(&mut SilenceGate::new(RATE), 30, 100), 0);
    }

    #[test]
    fn speech_keeps_its_start_and_its_ending_pause() {
        let mut gate = SilenceGate::new(RATE);
        passed(&mut gate, 30, 20);
        // Half a second of pre-roll plus the first loud chunk.
        assert_eq!(gate.push(chunk(2000)).len(), 6);
        let after = passed(&mut gate, 30, 50);
        assert!((15..=16).contains(&after), "{after}");
        assert!(gate.take_closed());
        assert!(!gate.take_closed());
    }

    #[test]
    fn a_soft_voice_still_opens_the_gate() {
        let mut gate = SilenceGate::new(RATE);
        passed(&mut gate, 30, 20);
        assert!(!gate.push(chunk(150)).is_empty());
    }

    #[test]
    fn a_steady_fan_is_learned() {
        let mut gate = SilenceGate::new(RATE);
        passed(&mut gate, 300, 600);
        assert_eq!(passed(&mut gate, 300, 50), 0);
        assert!(!gate.push(chunk(3000)).is_empty());
    }
}
