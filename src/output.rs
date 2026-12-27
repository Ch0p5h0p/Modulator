use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};

pub trait AudioStream: Send + 'static {
    fn next(&mut self) -> f64;
    fn peek(&self) -> f64;
}

pub struct Output {
    stream: cpal::Stream,
}

impl Output {
    pub fn new() -> Self {
        let host = cpal::default_host();
        let device = host.default_output_device().expect("no output device");
        let config = device.default_output_config().expect("no default output config");

        let stream = device.build_output_stream(
            config.into(),
            move |data: &mut [f32], _: &cpal::OutputCallbackInfo| {
                // Fill the buffer with silence (0.0 for f32)
                data.fill(0.0);
            },
            move |err| eprintln!("Stream error: {}", err),
            None,
        ).expect("Failed to create stream");

        Self {
            stream,
        }
    }

    pub fn play(&self) -> Result<(), cpal::Error> {
        self.stream.play()
    }

    pub fn pause(&self) -> Result<(), cpal::Error> {
        self.stream.pause()
    }

    pub fn set_stream<S: AudioStream>(&mut self, mut source: S) {
        let host = cpal::default_host();

        let device = host
            .default_output_device()
            .expect("No output device available");

        let supported_config = device.default_output_config().expect("no default output config");
        let config = supported_config.config();
        let channels = config.channels as usize;

        let stream = device
            .build_output_stream(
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
            )
            .expect("Failed to create stream");

        self.stream = stream;
    }
}
