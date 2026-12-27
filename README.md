# nova-sonometry

`#![no_std]` Rust crate for audio measurement units generic over `f32`, `f64`, and SIMD vector types.

## Features

| Feature | Default | Description |
|---------|---------|-------------|
| `std` | yes | Uses standard library float math |
| `libm` | no | Enables `no_std` math via `libm` (enable with `--no-default-features`) |
| `wide` | no | `UnitScalar` impls for `wide::{f32x4, f32x8, f64x2, f64x4}` |
| `portable-simd` | no | Nightly-only `UnitScalar` impls for `core::simd::Simd<{f32, f64}, N>` |
| `serde` | no | `Serialize` / `Deserialize` for all unit and marker types (transparent over the underlying scalar; `wide` SIMD values serialize as arrays) |
| `const-traits` | no | Nightly-only: makes `literals` traits `const` (usable in `const` contexts) |

One of `std` or `libm` must be enabled.

## API Reference

All unit types are `#[repr(transparent)]`, derive `Copy, Clone, Debug, Default, PartialEq, PartialOrd`, and expose `new(value)` / `get(self)`.

With the `serde` feature, unit types implement `Serialize` / `Deserialize` transparently over the underlying scalar (e.g. `Frequency<f64>` serializes as a JSON number). Marker-generic types (`Frequency<T, U>`, `Mel<T, S>`, `Phase<T, S>`, `PhaseIncrement<T, S>`) likewise serialize only the scalar; the marker is recovered from the Rust type. Marker types themselves (`Hertz`, `Htk`, `Normalized`, …) serialize as unit structs. `wide` SIMD scalars serialize as arrays of lanes when `wide` and `serde` are both enabled; `core::simd::Simd` does not implement `serde` upstream, so `portable-simd` values are not (de)serializable.

Logarithmic conversions clamp non-positive outputs to `T::min_finite()` (`f32::MIN` / `f64::MIN`) instead of producing `-inf`. Note: scaling a `T::MIN` sentinel further (e.g. `Octave(MIN) -> Semitones`, `Semitones(MIN) -> Cents`, or `Slaney` inverse `Mel(MIN) -> Hz`) can overflow back to `-inf`. Non-logarithmic edge cases follow IEEE float semantics (`Power(-1).to_amplitude()` returns `NaN`, `Bark` has a pole at `-1960 Hz`, and `Slaney`'s linear branch passes negative/infinite values through).

### Level (`amplitude`)

- `Amplitude<T>`: `unity()`, `zero()`, `to_decibel()` (`20 * log10`), `from_decibel(db)`, `to_power()`, `from_power(p)`
  - Ops: `*`, `/`, `*=`, `/=` (self and scalar `T`; dimensionless gain, closed under multiplication/division)
- `Power<T>`: `unity()`, `zero()`, `to_decibel()` (`10 * log10`), `from_decibel(db)`, `to_amplitude()`, `from_amplitude(a)`
  - Ops: `*`, `/`, `*=`, `/=` (self and scalar `T`)
- `Decibel<T>`: `zero()`, `to_amplitude()`, `from_amplitude(a)`, `to_power()`, `from_power(p)`
  - Ops: `+`, `-`, `+=`, `-=`, unary `-`, `* T`, `/ T` (+ assign)
- `From` impls: `Amplitude ↔ Decibel`, `Power ↔ Decibel`, `Amplitude ↔ Power`

### Pitch, Frequency & Intervals (`pitch`, `pitch::units`)

Uses 12-tone equal temperament with `A4 = 69.0 = 440.0 Hz`.

Unit markers (`pitch::units`, implementing `FrequencyUnit`): `Hertz` (cycles/sec), `CyclesPerSample` (`f / fs`, Nyquist `0.5`), `RadiansPerSample` (`2πf / fs`, Nyquist `π`).

- `Frequency<T, U = Hertz>`:
  - Constructors: `hertz(v)`, `cycles_per_sample(v)`, `radians_per_sample(v)`
  - `Frequency<T, Hertz>`: `to_midi()`, `to_cycles_per_sample(timing)`, `to_radians_per_sample(timing)` (`timing: impl SampleTiming<T>`)
  - `Frequency<T, CyclesPerSample>`: `from_hertz(freq, timing)`, `to_hertz(timing)`, `to_radians_per_sample()`
  - `Frequency<T, RadiansPerSample>`: `from_hertz(freq, timing)`, `to_hertz(timing)`, `to_cycles_per_sample()`
- `SampleRate<T>`: wraps `Frequency<T, Hertz>`; `new(freq)`, `get() -> Frequency<T, Hertz>`, `to_sample_dur()` (`f32`/`f64` only). `From` both ways with `Frequency<T, Hertz>`.
- `SampleDur<T>` (`f32`/`f64` only): one-sample duration in seconds (inverse of `SampleRate`); `new(seconds)`, `get()`, `from_nanos` / `to_nanos()` (round-nearest), `from_seconds_f32` / `from_seconds_f64`, `to_seconds_f32` / `to_seconds_f64`, `from_sample_rate` / `to_sample_rate`. `From` both ways with `SampleRate<T>`.
- `SampleTiming<T>`: implemented by `SampleRate<T>` and `SampleDur<T>`; `to_sample_rate()` / `to_sample_dur()`. Sample-rate-taking functions accept either (`SampleDur` avoids division).
  - Ops: `Freq ± Freq -> Freq`, `Freq / Freq -> Ratio`, `Freq * Ratio -> Freq`, `Freq / Ratio -> Freq`, `Freq * T -> Freq`, `Freq / T -> Freq` (+ assign), `Freq - MidiNote -> Semitones` (Hz), `Freq ± {Semitones, Cents, Octave} -> Freq` (+ assign)
- `MidiNote<T>` (fractional MIDI): `to_frequency()`
  - Ops: `MidiNote - {MidiNote, Freq} -> Semitones`, `MidiNote ± {Semitones, Cents, Octave, Ratio} -> MidiNote` (+ assign)
- `MidiNote<u8>` (integer MIDI): `to_frequency::<T>() -> Frequency<T, Hertz>`
  - Ops: `MidiNote - MidiNote -> Semitones<i16>`, `MidiNote ± Semitones<i16> -> MidiNote` (clamped `0..=127`, + assign). No naked-integer arithmetic, no fractional transpose.
- `Semitones<T>`: `to_ratio()`, `from_ratio(ratio)`
  - Ops: `±` (and mixed with `Cents`/`Octave`), unary `-`, `* T`, `/ T` (+ assign)
- `Semitones<i16>` (integer interval): `±`, unary `-` (saturating, + assign). No scaling, no naked-integer arithmetic.
- `Cents<T>` (`100` per semitone): `to_semitones()`, `from_semitones(st)`, `to_ratio()`, `from_ratio(ratio)`
  - Ops: `±` (and mixed with `Semitones`/`Octave`), unary `-`, `* T`, `/ T` (+ assign)
- `Octave<T>` (`12` semitones): `to_semitones()`, `from_semitones(st)`, `to_ratio()`, `from_ratio(ratio)`
  - Ops: `±` (and mixed with `Semitones`/`Cents`), unary `-`, `* T`, `/ T` (+ assign)
- `Ratio<T>`: `unity()`, `to_semitones()`, `from_semitones(st)`
  - Ops: `*`, `/`, `*=`, `/=` (self and scalar `T`)

`From` impls: `MidiNote ↔ Frequency<T, Hertz>`, `Frequency<T, CyclesPerSample> ↔ Frequency<T, RadiansPerSample>`, `Semitones ↔ Ratio`, `Semitones ↔ Cents`, `Ratio ↔ Cents`, `Semitones ↔ Octave`, `Ratio ↔ Octave`, `Cents ↔ Octave`. Integer variants are forward-only: `MidiNote<u8> -> MidiNote<T>` / `Frequency<T, Hertz>`, `Semitones<i16> -> Semitones<T>`; float→integer conversion is a compile error.

### Perceptual Scales (`perceptual`)

- `Mel<T, S = Htk>`: `from_frequency(freq)`, `to_frequency()` (markers: `Htk` default, `Slaney`)
- `Bark<T>`: `from_frequency(freq)`, `to_frequency()` (Traunmüller formula)
- `Erb<T>`: `from_frequency(freq)`, `to_frequency()` (Glasberg & Moore formula)
- `From` impls both ways with `Frequency<T>`

### Phase (`phase`)

Generic over `PhaseScale` markers `Normalized` (default, `[0, 1)`) and `Radians` (`[0, 2π)`).

- `Phase<T, S = Normalized>`: `zero()`, `to_radians()` / `to_normalized()` (`new` stores raw value; ops wrap results)
  - Ops: `Phase ± PhaseIncrement -> Phase` (+ assign, wrapped into `[0, FULL_TURN)`), `Phase - Phase -> PhaseIncrement` (wrapped difference)
- `PhaseIncrement<T, S = Normalized>`:
  - `from_frequency(freq, timing)` (`timing: impl SampleTiming<T>`; `SampleDur` avoids division), `from_cycles_per_sample(freq)`, `from_radians_per_sample(omega)`
  - Cross-scale: `to_radians()` / `to_normalized()`
  - Ops: `±`, unary `-`, `* T`, `/ T`, `* Ratio` (+ assign)

### Generic Scalar Trait (`scalar`)

- `UnitScalar`: `from_f64`, `min_finite`, `max`, `sqrt`, `floor`, `select_lt`, `log10`, `log2`, `exp2`, `exp10`

### Literals (`literals`)

Extension traits on primitives (Rust has no user-defined literals); import the trait to use them.

- `FloatLiterals` (`f32` / `f64`): `hz()`, `cycles_per_sample()`, `radians_per_sample()`, `midi_note()`, `semitones()`, `cents()`, `octave()`, `ratio()`, `amplitude()`, `power()`, `decibel()`, `sample_rate()`, `sample_dur()`, `mel()` (HTK), `mel_slaney()`, `bark()`, `erb()`, `phase()` (normalized), `phase_radians()`. E.g. `440.0.hz()`, `48_000.0.sample_rate()`.
- `MidiNoteLiterals` (`u8` only): `69u8.midi_note()`.
- `SemitonesLiterals` (`i16` only): `12i16.semitones()`.

Integer literal type is inferred from the trait impl (`69` -> `u8`, `12` -> `i16`); other integer types (`69i32`) have no impl. Without the nightly-only `const-traits` feature, methods are not `const`; use `::new` / `::hertz` in `const` contexts.

## Example

```rust
use nova_sonometry::perceptual::Slaney;
use nova_sonometry::phase::Radians;
use nova_sonometry::{Amplitude, Frequency, Mel, MidiNote, Phase, PhaseIncrement, SampleDur, Semitones};

let db = Amplitude::new(0.5_f32).to_decibel(); // ≈ -6.0206 dB
let interval: Semitones<f64> = Frequency::hertz(880.0) - MidiNote::new(69.0); // 12 st
let octave_up = Frequency::hertz(440.0) + interval; // 880.0 Hz
let mel: Mel<f64, Slaney> = Mel::from_frequency(octave_up);

let mut phase = Phase::<f64, Radians>::zero();
let inc = PhaseIncrement::from_frequency(octave_up, SampleDur::<f64>::new(1.0 / 48_000.0));
phase += inc;
```

Run the full walkthrough example with:

```sh
cargo run --example basics
```
