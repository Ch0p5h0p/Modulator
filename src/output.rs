use std::error::Error;

use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};

pub trait AudioStream: Send + 'static {
    fn next(&mut self) -> f64;
}

pub struct Output {
    stream: cpal::Stream,
}

impl Output {
    pub fn new<S: AudioStream>(
        mut source: S,
    ) -> Result<Self, Box<dyn Error>> {
        let host = cpal::default_host();

        let device = host
            .default_output_device()
            .ok_or("No output device available")?;

        let supported_config = device.default_output_config()?;
        let config = supported_config.config();
        let channels = config.channels as usize;

        let stream = device.build_output_stream(
            config,
            move |data: &mut [f32], _| {
                for frame in data.chunks_mut(channels) {
                    let sample = source.next() as f32;

                    for channel in frame {
                        *channel = sample;
                    }
                }
            },
            |err| eprintln!("Audio output error: {err}"),
            None,
        )?;

        Ok(Self { stream })
    }

    pub fn play(&self) -> Result<(), cpal::Error> {
        self.stream.play()
    }

    pub fn pause(&self) -> Result<(), cpal::Error> {
        self.stream.pause()
    }
}
