use crate::output::AudioStream;

pub type Waveform = fn(f64) -> f64;

pub struct Oscillator {
    waveform: Waveform,
    frequency: f64,
    sample_rate: f64,
    phase: f64,
}

impl Oscillator {
    pub fn new(waveform: Waveform, frequency: f64, sample_rate: f64) -> Self {
        Self {
            waveform,
            frequency,
            sample_rate,
            phase: 0.0,
        }
    }

    pub fn set_freq(&mut self, f: f64) {
        self.frequency = f;
    }

    pub fn get_freq(&self) -> f64 {
        self.frequency
    }

    pub fn sample(&mut self) -> f64 {
        let sample = (self.waveform)(self.phase);

        self.phase = (self.phase + self.frequency / self.sample_rate) % 1.0;

        sample
    }
}

impl AudioStream for Oscillator {
    fn next(&mut self) -> f64 {
        self.sample()
    }
}
