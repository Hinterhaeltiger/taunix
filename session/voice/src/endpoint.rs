//! When did the question start and end? Energy based: frames well above the room's noise floor
//! (tracked while waiting for the wake word) count as speech.

/// Level of 16-bit samples in dBFS.
pub fn level(pcm: &[i16]) -> f32 {
    let e = pcm.iter().map(|&s| (s as f64) * (s as f64)).sum::<f64>() / pcm.len().max(1) as f64;
    (10.0 * (e.max(1e-3) / (32768.0 * 32768.0)).log10()) as f32
}

/// Noise floor: follows quiet frames at once, louder ones only slowly (0.6 dB/s at 80 ms frames).
pub struct Floor(pub f32);

impl Floor {
    pub fn update(&mut self, db: f32) {
        self.0 = if db < self.0 { db } else { self.0 + 0.05 };
    }
}

pub const FRAME_MS: u32 = 80;
const SPEECH_DB: f32 = 10.0; // above the floor
const START_FRAMES: u32 = 4; // 320 ms of speech: the question has begun
const END_MS: u32 = 1000; // this much quiet after speech ends it
const WAIT_MS: u32 = 6000; // nothing said after the wake word: give up
const MAX_MS: u32 = 15000;

#[derive(Debug, PartialEq)]
pub enum Verdict {
    Continue,
    Done,
    Nothing,
}

#[derive(Default)]
pub struct Endpoint {
    ms: u32,
    speech: u32,
    quiet_ms: u32,
}

impl Endpoint {
    pub fn frame(&mut self, db: f32, floor: f32) -> Verdict {
        self.ms += FRAME_MS;
        if db > floor + SPEECH_DB {
            self.speech += 1;
            self.quiet_ms = 0;
        } else {
            self.quiet_ms += FRAME_MS;
        }
        let started = self.speech >= START_FRAMES;
        if started && (self.quiet_ms >= END_MS || self.ms >= MAX_MS) {
            Verdict::Done
        } else if !started && self.ms >= WAIT_MS {
            Verdict::Nothing
        } else {
            Verdict::Continue
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn question_then_quiet() {
        let mut e = Endpoint::default();
        for _ in 0..5 {
            assert_eq!(e.frame(-60.0, -60.0), Verdict::Continue);
        }
        for _ in 0..20 {
            assert_eq!(e.frame(-30.0, -60.0), Verdict::Continue);
        }
        for _ in 0..12 {
            assert_eq!(e.frame(-58.0, -60.0), Verdict::Continue);
        }
        assert_eq!(e.frame(-58.0, -60.0), Verdict::Done);
    }

    #[test]
    fn silence_gives_up() {
        let mut e = Endpoint::default();
        let v: Vec<_> = (0..80).map(|_| e.frame(-60.0, -60.0)).collect();
        assert_eq!(v[73], Verdict::Continue);
        assert_eq!(v[74], Verdict::Nothing);
    }

    #[test]
    fn floor_and_level() {
        let mut f = Floor(-40.0);
        f.update(-60.0);
        assert_eq!(f.0, -60.0);
        f.update(-20.0);
        assert!((f.0 + 59.95).abs() < 1e-4);
        assert!((level(&[16384; 100]) + 6.02).abs() < 0.01);
    }
}
