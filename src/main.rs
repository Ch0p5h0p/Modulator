use modulator::synthesis::*;
use modulator::output::Output;
use modulator::tuning::{TunedSynth, Tuning};

fn main() {
    let samplerate = 44100.0;

    // Simple sine oscillators
    let mut oscillator1 = Oscillator::new(
        |phase| (phase * std::f64::consts::TAU).sin(),
        440.0,
        samplerate
    );

    let oscillator2 = Oscillator::new(
        |phase| (phase * std::f64::consts::TAU).sin(),
        880.0,
        samplerate
    );

    // 12-TET @ 440.0
    let mut tuning = Tuning::equal_division(12, 2.0);
    tuning.set_ref(440.0);

    // Making a synth tuner for osc 1
    let mut tuned1 = TunedSynth::new(&tuning, &mut oscillator1);
    
    // set the pitch of osc1 to pitch 0, or 440.0 Hz
    tuned1.pitch(0);

    println!("osc1: {} | osc2: {}", oscillator1.get_freq(), oscillator2.get_freq());
    
    // Simple mixer with 0.1 gain
    let mut mixer = Mixer::new(0.1);
    mixer.add(oscillator1).add(oscillator2);

    // Output based on mixer
    let output = Output::new(mixer).expect("Failed to initialize audio output");

    // Run it
    output.play().expect("Failed to start audio output");

    // Keep the program alive while audio plays
    loop {
        std::thread::sleep(std::time::Duration::from_secs(1));
    }
}
