use crate::output::AudioStream;

pub type Waveform = fn(f64) -> f64;

#[derive(Clone)]
pub struct Oscillator {
    waveform: Waveform,
    frequency: f64,
    gain: f64,
    sample_rate: f64,
    phase: f64,
}

impl Oscillator {
    pub fn new(waveform: Waveform, frequency: f64, sample_rate: f64) -> Self {
        Self {
            waveform,
            frequency,
            gain: 1.0,
            sample_rate,
            phase: 0.0,
        }
    }

    pub fn set_freq(&mut self, f: f64) -> &mut Self {
        self.frequency = f;
        self
    }

    pub fn get_freq(&self) -> f64 {
        self.frequency
    }

    pub fn set_gain(&mut self, g: f64) -> &mut Self {
        self.gain = g;
        self
    }

    pub fn get_gain(&self) -> f64 {
        self.gain
    }

    pub fn sample(&mut self) -> f64 {
        let sample = (self.waveform)(self.phase) * self.gain;

        self.phase = (self.phase + self.frequency / self.sample_rate) % 1.0;

        sample
    }
}

impl AudioStream for Oscillator {
    fn next(&mut self) -> f64 {
        self.sample()
    }

    fn peek(&self) -> f64 {
        (self.waveform)(self.phase) * self.gain
    }
}
