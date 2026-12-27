//! Audio measurement units generic over scalar floats and SIMD vectors.
//!
//! ```
//! use nova_sonometry::perceptual::Slaney;
//! use nova_sonometry::phase::Radians;
//! use nova_sonometry::{Amplitude, Frequency, Mel, MidiNote, Phase, PhaseIncrement, SampleDur, Semitones};
//!
//! let db = Amplitude::new(0.5_f32).to_decibel();
//! assert!((db.get() - -6.0206).abs() < 1e-3);
//!
//! let interval: Semitones<f64> = Frequency::hertz(880.0) - MidiNote::new(69.0);
//! assert!((interval.get() - 12.0).abs() < 1e-12);
//!
//! let octave_up = Frequency::hertz(440.0) + interval;
//! let _mel: Mel<f64, Slaney> = Mel::from_frequency(octave_up);
//!
//! let mut phase = Phase::<f64, Radians>::zero();
//! let inc = PhaseIncrement::from_frequency(octave_up, SampleDur::<f64>::new(1.0 / 48_000.0));
//! phase += inc;
//! ```

#![no_std]
#![cfg_attr(feature = "portable-simd", feature(portable_simd))]
#![cfg_attr(feature = "const-traits", feature(const_trait_impl))]
#![warn(clippy::cognitive_complexity)]

#[cfg(not(any(feature = "std", feature = "libm")))]
compile_error!("enable either the `std` or `libm` feature for math operations");

#[cfg(feature = "std")]
extern crate std;

pub mod amplitude;
pub mod literals;
pub mod perceptual;
pub mod phase;
pub mod pitch;
pub mod scalar;

pub use amplitude::{Amplitude, Decibel, Power};
pub use literals::{FloatLiterals, MidiNoteLiterals, SemitonesLiterals};
pub use perceptual::{Bark, Erb, Mel};
pub use phase::{Phase, PhaseIncrement};
pub use pitch::{
    Cents, Frequency, MidiNote, Octave, Ratio, SampleDur, SampleRate, SampleTiming, Semitones,
};
pub use scalar::UnitScalar;
