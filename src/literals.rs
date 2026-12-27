//! Literal-style constructors on primitive scalars (Rust has no user-defined literals).
//!
//! Methods are extension traits: import the trait to use them.
//!
//! ```
//! use nova_sonometry::literals::*;
//!
//! let a4 = 440.0.hz();
//! assert_eq!(a4.get(), 440.0);
//!
//! let note = 69u8.midi_note();
//! assert_eq!(note.get(), 69);
//!
//! let interval = 12i16.semitones();
//! assert_eq!(interval.get(), 12);
//! ```
//!
//! Float literals default to `f64`; suffix for `f32` (`440.0_f32.hz()`).
//! Integer literal type is inferred from the trait impl (`69` -> `u8`,
//! `12` -> `i16`); other integer types (`69i32`) have no literal impl.
//!
//! Without the nightly-only `const-traits` feature, trait methods are not
//! `const` (stable Rust forbids `const fn` in traits); use the `::new` /
//! `::hertz` constructors in `const` contexts. With `const-traits`, the
//! traits are `const` and methods work in `const` contexts.

use crate::amplitude::{Amplitude, Decibel, Power};
use crate::perceptual::{Bark, Erb, Mel, Slaney};
use crate::phase::{Phase, Radians};
use crate::pitch::{
    Cents, CyclesPerSample, Frequency, Hertz, MidiNote, Octave, RadiansPerSample, Ratio, SampleDur,
    SampleRate, Semitones,
};

macro_rules! impl_float_literals {
    ($ty:ty, $($c:tt)?) => {
        $($c)? impl FloatLiterals for $ty {
            #[inline]
            fn hz(self) -> Frequency<Self, Hertz> {
                Frequency::hertz(self)
            }

            #[inline]
            fn cycles_per_sample(self) -> Frequency<Self, CyclesPerSample> {
                Frequency::cycles_per_sample(self)
            }

            #[inline]
            fn radians_per_sample(self) -> Frequency<Self, RadiansPerSample> {
                Frequency::radians_per_sample(self)
            }

            #[inline]
            fn midi_note(self) -> MidiNote<Self> {
                MidiNote::new(self)
            }

            #[inline]
            fn semitones(self) -> Semitones<Self> {
                Semitones::new(self)
            }

            #[inline]
            fn cents(self) -> Cents<Self> {
                Cents::new(self)
            }

            #[inline]
            fn octave(self) -> Octave<Self> {
                Octave::new(self)
            }

            #[inline]
            fn ratio(self) -> Ratio<Self> {
                Ratio::new(self)
            }

            #[inline]
            fn amplitude(self) -> Amplitude<Self> {
                Amplitude::new(self)
            }

            #[inline]
            fn power(self) -> Power<Self> {
                Power::new(self)
            }

            #[inline]
            fn decibel(self) -> Decibel<Self> {
                Decibel::new(self)
            }

            #[inline]
            fn sample_rate(self) -> SampleRate<Self> {
                SampleRate::new(Frequency::hertz(self))
            }

            #[inline]
            fn sample_dur(self) -> SampleDur<Self> {
                SampleDur::<$ty>::new(self)
            }

            #[inline]
            fn mel(self) -> Mel<Self> {
                Mel::new(self)
            }

            #[inline]
            fn mel_slaney(self) -> Mel<Self, Slaney> {
                Mel::new(self)
            }

            #[inline]
            fn bark(self) -> Bark<Self> {
                Bark::new(self)
            }

            #[inline]
            fn erb(self) -> Erb<Self> {
                Erb::new(self)
            }

            #[inline]
            fn phase(self) -> Phase<Self> {
                Phase::new(self)
            }

            #[inline]
            fn phase_radians(self) -> Phase<Self, Radians> {
                Phase::new(self)
            }
        }
    };
}

macro_rules! define_float_literals {
    ($($c:tt)?) => {
        /// Literal constructors for `f32` and `f64` scalars.
        pub $($c)? trait FloatLiterals: Sized {
            /// `Frequency<Self, Hertz>` (e.g. `440.0.hz()`).
            fn hz(self) -> Frequency<Self, Hertz>;

            /// `Frequency<Self, CyclesPerSample>`.
            fn cycles_per_sample(self) -> Frequency<Self, CyclesPerSample>;

            /// `Frequency<Self, RadiansPerSample>`.
            fn radians_per_sample(self) -> Frequency<Self, RadiansPerSample>;

            /// `MidiNote<Self>`.
            fn midi_note(self) -> MidiNote<Self>;

            /// `Semitones<Self>`.
            fn semitones(self) -> Semitones<Self>;

            /// `Cents<Self>`.
            fn cents(self) -> Cents<Self>;

            /// `Octave<Self>`.
            fn octave(self) -> Octave<Self>;

            /// `Ratio<Self>`.
            fn ratio(self) -> Ratio<Self>;

            /// `Amplitude<Self>`.
            fn amplitude(self) -> Amplitude<Self>;

            /// `Power<Self>`.
            fn power(self) -> Power<Self>;

            /// `Decibel<Self>`.
            fn decibel(self) -> Decibel<Self>;

            /// `SampleRate<Self>`.
            fn sample_rate(self) -> SampleRate<Self>;

            /// `SampleDur<Self>` (seconds).
            fn sample_dur(self) -> SampleDur<Self>;

            /// `Mel<Self, Htk>` (HTK scale, the default).
            fn mel(self) -> Mel<Self>;

            /// `Mel<Self, Slaney>`.
            fn mel_slaney(self) -> Mel<Self, Slaney>;

            /// `Bark<Self>`.
            fn bark(self) -> Bark<Self>;

            /// `Erb<Self>`.
            fn erb(self) -> Erb<Self>;

            /// `Phase<Self, Normalized>`.
            fn phase(self) -> Phase<Self>;

            /// `Phase<Self, Radians>`.
            fn phase_radians(self) -> Phase<Self, Radians>;
        }

        impl_float_literals!(f32, $($c)?);
        impl_float_literals!(f64, $($c)?);
    };
}

#[cfg(not(feature = "const-traits"))]
define_float_literals!();
#[cfg(feature = "const-traits")]
define_float_literals!(const);

macro_rules! define_midi_note_literals {
    ($($c:tt)?) => {
        /// Literal constructor for integer MIDI notes. Implemented only for `u8`.
        pub $($c)? trait MidiNoteLiterals: Sized {
            /// `MidiNote<Self>` (e.g. `69u8.midi_note()`).
            fn midi_note(self) -> MidiNote<Self>;
        }

        $($c)? impl MidiNoteLiterals for u8 {
            #[inline]
            fn midi_note(self) -> MidiNote<Self> {
                MidiNote::new(self)
            }
        }
    };
}

#[cfg(not(feature = "const-traits"))]
define_midi_note_literals!();
#[cfg(feature = "const-traits")]
define_midi_note_literals!(const);

macro_rules! define_semitones_literals {
    ($($c:tt)?) => {
        /// Literal constructor for integer semitone intervals. Implemented only for `i16`.
        pub $($c)? trait SemitonesLiterals: Sized {
            /// `Semitones<Self>` (e.g. `12i16.semitones()`).
            fn semitones(self) -> Semitones<Self>;
        }

        $($c)? impl SemitonesLiterals for i16 {
            #[inline]
            fn semitones(self) -> Semitones<Self> {
                Semitones::new(self)
            }
        }
    };
}

#[cfg(not(feature = "const-traits"))]
define_semitones_literals!();
#[cfg(feature = "const-traits")]
define_semitones_literals!(const);

/// ```compile_fail
/// use nova_sonometry::MidiNoteLiterals;
/// let _ = 69i32.midi_note();
/// ```
///
/// ```compile_fail
/// use nova_sonometry::SemitonesLiterals;
/// let _ = 12i32.semitones();
/// ```
#[cfg(doctest)]
mod compile_fail_examples {}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::perceptual::Htk;
    use core::f64::consts::FRAC_PI_2;

    #[test]
    fn float_literals_f64() {
        let f: Frequency<f64, Hertz> = 440.0.hz();
        assert_eq!(f.get(), 440.0);
        let cps: Frequency<f64, CyclesPerSample> = 0.25.cycles_per_sample();
        assert_eq!(cps.get(), 0.25);
        let rad: Frequency<f64, RadiansPerSample> = FRAC_PI_2.radians_per_sample();
        assert_eq!(rad.get(), FRAC_PI_2);
        assert_eq!(69.0.midi_note().get(), 69.0);
        assert_eq!(12.0.semitones().get(), 12.0);
        assert_eq!(50.0.cents().get(), 50.0);
        assert_eq!(1.0.octave().get(), 1.0);
        assert_eq!(2.0.ratio().get(), 2.0);
        assert_eq!(0.5.amplitude().get(), 0.5);
        assert_eq!(1.0.power().get(), 1.0);
        assert_eq!((-6.02).decibel().get(), -6.02);
        assert_eq!(48_000.0.sample_rate().get().get(), 48_000.0);
        let dur: SampleDur<f64> = (1.0 / 48_000.0).sample_dur();
        assert_eq!(dur.get(), 1.0 / 48_000.0);
        let mel: Mel<f64, Htk> = 917.0.mel();
        assert_eq!(mel.get(), 917.0);
        let mel_s: Mel<f64, Slaney> = 13.2.mel_slaney();
        assert_eq!(mel_s.get(), 13.2);
        assert_eq!(7.78.bark().get(), 7.78);
        assert_eq!(14.67.erb().get(), 14.67);
        assert_eq!(0.25.phase().get(), 0.25);
        let ph: Phase<f64, Radians> = 1.57.phase_radians();
        assert_eq!(ph.get(), 1.57);
    }

    #[test]
    fn float_literals_f32() {
        let f: Frequency<f32, Hertz> = 440.0_f32.hz();
        assert_eq!(f.get(), 440.0_f32);
        assert_eq!(69.0_f32.midi_note().get(), 69.0_f32);
        assert_eq!(48_000.0_f32.sample_rate().get().get(), 48_000.0_f32);
        assert_eq!((0.25_f32).sample_dur().get(), 0.25_f32);
        assert_eq!((0.5_f32).amplitude().get(), 0.5_f32);
    }

    #[test]
    fn integer_literals() {
        let note: MidiNote<u8> = 69u8.midi_note();
        assert_eq!(note.get(), 69);
        let interval: Semitones<i16> = 12i16.semitones();
        assert_eq!(interval.get(), 12);
    }

    #[cfg(feature = "const-traits")]
    #[test]
    fn const_literals() {
        const A4: Frequency<f64, Hertz> = 440.0.hz();
        assert_eq!(A4.get(), 440.0);
        const NOTE: MidiNote<u8> = 69.midi_note();
        assert_eq!(NOTE.get(), 69);
        const INTERVAL: Semitones<i16> = 12.semitones();
        assert_eq!(INTERVAL.get(), 12);
        const SR: SampleRate<f64> = 48_000.0.sample_rate();
        assert_eq!(SR.get().get(), 48_000.0);
    }
}
