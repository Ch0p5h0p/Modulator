use crate::output::AudioStream;

#[derive(Clone)]
pub struct Mixer<S: AudioStream + Clone> {
    streams: Vec<Box<S>>,
    gain: f64,
}

impl<S: AudioStream + Clone> Mixer<S> {
    pub fn new(gain: f64) -> Self {
        Self {
            streams: Vec::new(),
            gain,
        }
    }

    pub fn add(&mut self, stream: S) -> &mut Self {
        self.streams.push(Box::new(stream));
        self
    }

    pub fn set_gain(&mut self, gain: f64) {
        self.gain = gain;
    }

    pub fn get_gain(&mut self) -> f64 {
        self.gain
    }

    pub fn stream(&mut self, idx: usize) -> &mut Box<S> {
        self.streams.get_mut(idx).expect(format!("No stream found at index {idx}").as_str())
    }

}

impl<S: AudioStream + Clone> AudioStream for Mixer<S> {
    fn next(&mut self) -> f64 {
        self.streams.iter_mut().map(|stream| stream.next()).sum::<f64>() * self.gain
    }

    fn peek(&self) -> f64 {
        self.streams.iter().map(|stream| stream.peek()).sum::<f64>() * self.gain
    }
}
