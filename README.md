# Modulator
An audio and music experiment library for Rust

## Planned Features
*Note: these are likely to change (even more likely to extend lol) as I keep working. Also these are marked for INITIAL completion, not for finished in terms of updates*
- [x] [Synthesis](#synthesis)
- [x] [Tuning](#tuning)
- [ ] [Sequencing](#sequencing) (NEXT)
- [ ] [Effects](#effects)
- [ ] [Interactive](#interactive)
- [ ] [Input](#input)

### Synthesis
Oscillators, oscillator mixing, that sort of stuff

#### Important stuff
```rust
pub type Waveform = fn(f64) -> f64;

pub struct Oscillator {
    waveform: Waveform,
    frequency: f64,
    sample_rate: f64,
    phase: f64,
}
```

### Tuning
Things like standard tuning, equal tuning, etc.

#### Important stuff
```rust
pub struct Tuning {
    pub ref_freq: f64,
    mapping: Box<dyn Fn(i32) -> f64 + Send + Sync>,
    pitch_names: HashMap<String, i32>
}

pub struct TunedSynth<'a> {
    tuning: &'a Tuning,
    synth: &'a mut Oscillator,
}
```

### Sequencing
Simple sequencing for different sources

### Effects
EQ, compression, distortion, reverb, etc

### Interactive
Things for TUI, interactive controls, and more

### Input
Audio and midi input to work with things like microphones, electric instruments, and midi keyboards
