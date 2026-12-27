use modulator::interactive::{WaveBuffer, WaveBufferOptions};
use modulator::output::{AudioStream, Output};
use modulator::synthesis::*;
use modulator::tuning::{MultiTuner, Tuner, Tuning};

fn basic(output: &mut Output) {
    let samplerate = 44100.0;

    // Simple sine oscillators
    let mut oscillator1 = Oscillator::new(
        |phase| (phase * std::f64::consts::TAU).sin(),
        440.0,
        samplerate,
    );

    let oscillator2 = Oscillator::new(
        |phase| (phase * std::f64::consts::TAU).sin(),
        440.0,
        samplerate,
    );

    // 12-TET @ 440.0
    let mut tuning = Tuning::equal_division(12, 2.0);
    tuning.set_ref(440.0);

    // Making a synth tuner for osc 1
    let mut tuned1 = Tuner::new(&mut tuning, &mut oscillator1);

    // set the pitch of osc1 to pitch 0, or 440.0 Hz
    tuned1.pitch(0);

    println!(
        "osc1: {} | osc2: {}",
        oscillator1.get_freq(),
        oscillator2.get_freq()
    );

    // Simple mixer with 0.1 gain
    let mut mixer = Mixer::new(0.1);
    mixer.add(oscillator1).add(oscillator2);

    output.set_stream(mixer);

    // Run it
    output.play().expect("Failed to start audio output");

    loop {
        std::thread::sleep(std::time::Duration::from_secs(1));
    }
}

fn just_intonation(output: &mut Output) {
    // 12-TET @ 440.0
    let mut standard = Tuning::equal_division(12, 2.0);
    standard.set_ref(440.0);

    // JI
    let mut just = Tuning::ratios(
        vec![
            1.0 / 1.0,
            16.0 / 15.0,
            9.0 / 8.0,
            6.0 / 5.0,
            5.0 / 4.0,
            4.0 / 3.0,
            64.0 / 45.0,
            3.0 / 2.0,
            8.0 / 5.0,
            5.0 / 3.0,
            9.0 / 5.0,
            15.0 / 8.0,
            2.0 / 1.0,
        ],
        2.0,
    );

    // To play any chord in just intonation, set
    // the just intonation's reference to the root's
    // pitch from the standard tuning

    let samplerate = 44100.0;

    // Simple sine oscillators
    let mut osc1 = Oscillator::new(
        |phase| (phase * std::f64::consts::TAU).sin(),
        440.0,
        samplerate,
    );

    let mut osc2 = Oscillator::new(
        |phase| (phase * std::f64::consts::TAU).sin(),
        440.0,
        samplerate,
    );

    let mut osc3 = Oscillator::new(
        |phase| (phase * std::f64::consts::TAU).sin(),
        440.0,
        samplerate,
    );

    let mut tuner = MultiTuner::new(&mut just, vec![
        &mut osc1,
        &mut osc2,
        &mut osc3
    ]);

    // Set JI's reference pitch to C (A+3)
    tuner.tuning().set_ref(standard.pitch(3-12));

    tuner.pitches(vec![0, 4, 7]);

    let mut mixer = Mixer::new(0.1);
    mixer.add(osc1).add(osc2).add(osc3);

    let mut wavedisp = WaveBuffer::new(512, 512, WaveBufferOptions { title: "JI", targetfps: 120, borderless: true, transparent: true });
    wavedisp.set_gain(320.0);

    output.set_stream(mixer.clone());

    output.play().expect("Failed to start audio output");

    loop {
        wavedisp.update(mixer.next());
        // std::thread::sleep(std::time::Duration::from_secs(1));
    }
}

fn main() {
    let mut out = Output::new();
    just_intonation(&mut out);
}
