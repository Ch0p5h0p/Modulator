use std::collections::VecDeque;

use minifb::{Scale, Window, WindowOptions};

use crate::output::AudioStream;

pub struct WaveBufferOptions<'a> {
    pub title: &'a str,
    pub targetfps: usize,
    pub borderless: bool,
    pub transparent: bool
}

pub struct WaveBuffer {
    width: usize,
    height: usize,
    window: Window,
    timebuffer: VecDeque<f64>,
    gain: f64,
}

impl WaveBuffer {
    pub fn new(width: usize, height: usize, options: WaveBufferOptions) -> Self {
        let mut window = Window::new(
            options.title,
            width,
            height,
            WindowOptions {
                scale: Scale::X2,
                borderless: options.borderless,
                transparency: options.transparent,
                ..WindowOptions::default()
            },
        ).unwrap();

        window.set_target_fps(options.targetfps);

        let timebuffer = vec![0f64; width].into();

        Self {
            width,
            height,
            window,
            timebuffer,
            gain: 1.0,
        }
    }

    pub fn set_gain(&mut self, gain: f64) {
        self.gain = gain;
    }

    pub fn get_gain(&self) -> f64 {
        self.gain
    }

    pub fn index2d(&self, x: usize, y: usize) -> usize {
        (y * self.width) + x
    }

    pub fn index1d(&self, index: usize) -> (usize, usize) {
        (index % self.width, index / self.width)
    }

    // TODO: custom color
    pub fn create_rgb_buf(&mut self) -> Vec<u32> {
        let mut out: Vec<u32> = vec![0u32; self.width * self.height];

        let center = self.height / 2;

        for x in 0..self.width {
            let y = (center as f64 - self.timebuffer[x] * self.gain)
                .round()
                .clamp(0.0, (self.height - 1) as f64) as usize;
            out[self.index2d(x, y)] = 0x00FFFFFFu32
        }

        out
    }

    pub fn push_timebuffer(&mut self, val: f64) {
        if self.timebuffer.len() == self.width {
            self.timebuffer.pop_front();
        }

        self.timebuffer.push_back(val);
    }

    pub fn update(&mut self, val: f64) {
        self.push_timebuffer(val);
        let buffer = self.create_rgb_buf();
        self.window.update_with_buffer(&buffer, self.width, self.height).unwrap();
        if self.window.is_key_pressed(minifb::Key::Q, minifb::KeyRepeat::No) {
            std::process::exit(0);
        }
    }
}
