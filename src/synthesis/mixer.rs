use crate::output::AudioStream;

pub struct Mixer {
    streams: Vec<Box<dyn AudioStream>>,
    gain: f64,
}

impl Mixer {
    pub fn new(gain: f64) -> Self {
        Self {
            streams: Vec::new(),
            gain,
        }
    }

    pub fn add(&mut self, stream: impl AudioStream + 'static) -> &mut Self {
        self.streams.push(Box::new(stream));
        self
    }

    pub fn set_gain(&mut self, gain: f64) {
        self.gain = gain;
    }
    pub fn get_gain(&mut self) -> f64 {
        self.gain
    }
}

impl AudioStream for Mixer {
    fn next(&mut self) -> f64 {
        self.streams.iter_mut().map(|stream| stream.next()).sum::<f64>() * self.gain
    }
}
