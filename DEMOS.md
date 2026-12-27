# Demos

Currently, all the demos reside in `main.rs` as their own functions

## Demo 1: Basic
Firstly, define our sample rate of 44100 samples/second
```rust
let samplerate = 44100.0;
```

Then define two sine wave oscillators, initalized to the base frequency of 440 Hz
```rust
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
```

Define our tuning, based on the standard western 12 tone, equally tuned scale using a reference pitch of 440 Hz
```rust
let mut tuning = Tuning::equal_division(12, 2.0);
tuning.set_ref(440.0);
```

Make a tuner for the first oscillator and play pitch 0 (A 440)
```rust
let mut tuned1 = Tuner::new(&mut tuning, &mut oscillator1);
tuned1.pitch(0);
```

Make a mixer to combine the two waves
```rust
let mut mixer = Mixer::new(0.1);
mixer.add(oscillator1).add(oscillator2);
```

Define our output and set the mixer as our output stream, then play it, looping after to make sure we keep going until the program ends
```rust
let mut output = Output::new();
output.set_stream(mixer);
output.play().expect("Failed to start audio output");

loop {
    std::thread::sleep(std::time::Duration::from_secs(1));
}
```

## Demo 2: Just Intonation
Firstly, define 12-TET @ 440 tuning as we did in demo 1
```rust
let mut standard = Tuning::equal_division(12, 2.0);
standard.set_ref(440.0);
```

Now define our tuning for just intonation
```rust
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
```

Define three oscillators
```rust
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
```

And our tuner for all three
```rust
let mut tuner = MultiTuner::new(&mut just, vec![
    &mut osc1,
    &mut osc2,
    &mut osc3
]);
```

We want to play a C major chord, so we define our just intonation reference pitch as C from our standard pitches. Then we set the notes to the C major chord pitch indices (you don't HAVE to use raw indices, since tunings include the option to name your notes, but I don't use that here)
```rust
tuner.tuning().set_ref(standard.pitch(3-12));

tuner.pitches(vec![
    0, // C (ref + 0)
    4, // E (ref + 4)
    7  // G (ref + 7)
]);
```

Now make our mixer and output and play it
```rust
let mut mixer = Mixer::new(0.1);
mixer.add(osc1).add(osc2).add(osc3);

let mut output = Output::new();
output.set_stream(mixer);

output.play().expect("Failed to start audio output");

loop {
    std::thread::sleep(std::time::Duration::from_secs(1));
}
```

*(in the demo I also include some code to show a waveform chart, but the code provided works standalone in a `main` function)*
