use std::collections::HashMap;

use crate::synthesis::Oscillator;

pub struct Tuning {
    pub ref_freq: f64,
    mapping: Box<dyn Fn(i32) -> f64 + Send + Sync>,
    pitch_names: HashMap<String, i32>
}

impl Tuning {
    pub fn equal_division(divisions: i32, period: f64) -> Self {
        Self {
            ref_freq: 440.0,
            mapping: Box::new(move |pitch| {
                period.powf(pitch as f64 / divisions as f64)
            }),
            pitch_names: HashMap::new(),
        }
    }
    pub fn ratios(ratios: Vec<f64>, period: f64) -> Self {
        Self {
            ref_freq: 440.0,
            mapping: Box::new(move |pitch| {
                let cycle = pitch / ratios.len() as i32;
                let degree = pitch as usize % ratios.len();
                ratios[degree] * period.powi(cycle as i32)
            }),
            pitch_names: HashMap::new(),
        }
    }

    pub fn custom(f: impl Fn(i32) -> f64 + Send + Sync + 'static) -> Self {
        Self {
            ref_freq: 440.0,
            mapping: Box::new(f),
            pitch_names: HashMap::new(),
        }
    }

    pub fn set_ref(&mut self, freq: f64) {
        self.ref_freq = freq;
    }

    pub fn name(&mut self, pitch: i32, name: String) -> &mut Self {
        self.pitch_names.insert(name, pitch);
        self
    }

    pub fn pitch(&self, pitch: i32) -> f64 {
        self.ref_freq * (self.mapping)(pitch)
    }

    pub fn named_pitch(&self, pitch_name: &str) -> f64 {
        let pitch = self.pitch_names.get(pitch_name).expect(format!("pitch named {pitch_name} doesn't exist").as_str());
        self.ref_freq * (self.mapping)(*pitch)
    }
}

pub struct Tuner<'a> {
    tuning: &'a mut Tuning,
    synth: &'a mut Oscillator,
}

impl<'a> Tuner<'a> {
    pub fn new(tuning: &'a mut Tuning, synth: &'a mut Oscillator) -> Self {
        Self {
            tuning,
            synth,
        }
    }

    pub fn pitch(&mut self, pitch: i32) -> f64 {
        self.synth.set_freq(self.tuning.pitch(pitch));
        self.synth.sample()
    }

    pub fn named_pitch(&mut self, name: &str) -> f64 {
        self.synth.set_freq(self.tuning.named_pitch(name));
        self.synth.sample()
    }
}

pub struct MultiTuner<'a> {
    tuning: &'a mut Tuning,
    synths: Vec<&'a mut Oscillator>,
}

impl<'a> MultiTuner<'a> {
    pub fn new(tuning: &'a mut Tuning, synths: Vec<&'a mut Oscillator>) -> Self {
        Self {
            tuning,
            synths,
        }
    }

    pub fn pitches(&mut self, mut pitches: Vec<i32>) -> f64 {
        let mut sample = 0.0;
        for (i, p) in pitches.iter_mut().enumerate() {
            sample += self.synths.get_mut(i).expect(&format!("synth {i} doesn't exist")).set_freq(self.tuning.pitch(*p)).sample();
        }

        sample
    }

    pub fn named_pitches(&mut self, mut names: Vec<&str>) -> f64 {
        let mut sample = 0.0;
        for (i, p) in names.iter_mut().enumerate() {
            sample += self.synths.get_mut(i).expect(&format!("synth {i} doesn't exist")).set_freq(self.tuning.named_pitch(*p)).sample();
        }

        sample
    }

    pub fn tuning(&mut self) -> &mut Tuning {
        self.tuning
    }
}
