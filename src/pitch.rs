//! Pitch, frequency, and interval units with equal-temperament conversions (`A4 = 69.0 = 440.0 Hz`).

pub mod units;

pub use units::{CyclesPerSample, FrequencyUnit, Hertz, RadiansPerSample};

use core::f64::consts::TAU;
use core::marker::PhantomData;
use core::ops::{Add, AddAssign, Div, DivAssign, Mul, MulAssign, Neg, Sub, SubAssign};

use crate::scalar::UnitScalar;

const INV_TAU: f64 = 1.0 / TAU;
const SEMITONES_PER_OCTAVE: f64 = 12.0;
const INV_SEMITONES_PER_OCTAVE: f64 = 1.0 / 12.0;
const CENTS_PER_SEMITONE: f64 = 100.0;
const INV_CENTS_PER_SEMITONE: f64 = 1.0 / 100.0;
const CENTS_PER_OCTAVE: f64 = 1200.0;
const INV_CENTS_PER_OCTAVE: f64 = 1.0 / 1200.0;
const MIDI_A4: f64 = 69.0;
const DEFAULT_A4_HZ: f64 = 440.0;

/// Frequency generic over unit marker `U` (defaults to [`Hertz`]).
#[repr(transparent)]
#[derive(Copy, Clone, Debug, Default, PartialEq, PartialOrd)]
pub struct Frequency<T, U = Hertz>(pub T, PhantomData<U>);

/// Strong type for a sample rate, wrapping [`Frequency`] in [`Hertz`].
#[repr(transparent)]
#[derive(Copy, Clone, Debug, Default, PartialEq, PartialOrd)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(transparent))]
pub struct SampleRate<T>(pub Frequency<T, Hertz>);

/// Duration of one sample in seconds (inverse of [`SampleRate`]); `f32`/`f64` only.
#[repr(transparent)]
#[derive(Copy, Clone, Debug, Default, PartialEq, PartialOrd)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(transparent))]
pub struct SampleDur<T>(pub T);

/// Sample timing given as either a [`SampleRate`] or a [`SampleDur`], in scalar `T`.
pub trait SampleTiming<T> {
    /// Sample rate in Hz.
    fn to_sample_rate(self) -> T;

    /// Duration of one sample in seconds.
    fn to_sample_dur(self) -> T;
}

/// MIDI note number (`A4 = 69.0` fractional, `69` for `u8`).
#[repr(transparent)]
#[derive(Copy, Clone, Debug, Default, PartialEq, PartialOrd)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(transparent))]
pub struct MidiNote<T>(pub T);

/// Musical interval in semitones (difference between two pitches).
#[repr(transparent)]
#[derive(Copy, Clone, Debug, Default, PartialEq, PartialOrd)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(transparent))]
pub struct Semitones<T>(pub T);

/// Musical interval in cents (`100` cents per semitone, `1200` per octave).
#[repr(transparent)]
#[derive(Copy, Clone, Debug, Default, PartialEq, PartialOrd)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(transparent))]
pub struct Cents<T>(pub T);

/// Pitch interval in octaves (`12` semitones, `log2(ratio)`).
#[repr(transparent)]
#[derive(Copy, Clone, Debug, Default, PartialEq, PartialOrd)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(transparent))]
pub struct Octave<T>(pub T);

/// Frequency ratio (dimensionless multiplier between two frequencies).
#[repr(transparent)]
#[derive(Copy, Clone, Debug, Default, PartialEq, PartialOrd)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(transparent))]
pub struct Ratio<T>(pub T);

#[cfg(feature = "serde")]
impl<T: serde::Serialize, U> serde::Serialize for Frequency<T, U> {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serde::Serialize::serialize(&self.0, serializer)
    }
}

#[cfg(feature = "serde")]
impl<'de, T: serde::Deserialize<'de>, U> serde::Deserialize<'de> for Frequency<T, U> {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        <T as serde::Deserialize<'de>>::deserialize(deserializer)
            .map(|value| Self(value, PhantomData))
    }
}

impl<T: UnitScalar> SampleRate<T> {
    #[inline]
    pub const fn new(freq: Frequency<T, Hertz>) -> Self {
        Self(freq)
    }

    #[inline]
    pub const fn get(self) -> Frequency<T, Hertz> {
        self.0
    }
}

impl<T: UnitScalar> SampleTiming<T> for SampleRate<T> {
    #[inline]
    fn to_sample_rate(self) -> T {
        self.0.0
    }

    #[inline]
    fn to_sample_dur(self) -> T {
        T::from_f64(1.0) / self.0.0
    }
}

macro_rules! impl_sample_rate_dur {
    ($ty:ty) => {
        impl SampleRate<$ty> {
            #[inline]
            pub fn to_sample_dur(self) -> SampleDur<$ty> {
                SampleDur::<$ty>::from_sample_rate(self)
            }
        }

        impl SampleDur<$ty> {
            #[inline]
            pub const fn new(seconds: $ty) -> Self {
                Self(seconds)
            }

            #[inline]
            pub const fn get(self) -> $ty {
                self.0
            }

            #[inline]
            pub fn from_nanos(nanos: u64) -> Self {
                Self((nanos as f64 / 1_000_000_000.0) as $ty)
            }

            #[inline]
            pub fn to_nanos(self) -> u64 {
                #[cfg(feature = "std")]
                {
                    (self.0 as f64 * 1_000_000_000.0).round() as u64
                }
                #[cfg(all(not(feature = "std"), feature = "libm"))]
                {
                    libm::round(self.0 as f64 * 1_000_000_000.0) as u64
                }
            }

            #[inline]
            pub fn from_seconds_f32(seconds: f32) -> Self {
                Self(seconds as $ty)
            }

            #[inline]
            pub fn from_seconds_f64(seconds: f64) -> Self {
                Self(seconds as $ty)
            }

            #[inline]
            pub fn to_seconds_f32(self) -> f32 {
                self.0 as f32
            }

            #[inline]
            pub fn to_seconds_f64(self) -> f64 {
                self.0 as f64
            }

            #[inline]
            pub fn from_sample_rate(sample_rate: SampleRate<$ty>) -> Self {
                Self(1.0 / sample_rate.0.0)
            }

            #[inline]
            pub fn to_sample_rate(self) -> SampleRate<$ty> {
                SampleRate::new(Frequency::hertz(1.0 / self.0))
            }
        }

        impl From<SampleRate<$ty>> for SampleDur<$ty> {
            #[inline]
            fn from(value: SampleRate<$ty>) -> Self {
                Self::from_sample_rate(value)
            }
        }

        impl From<SampleDur<$ty>> for SampleRate<$ty> {
            #[inline]
            fn from(value: SampleDur<$ty>) -> Self {
                value.to_sample_rate()
            }
        }

        impl SampleTiming<$ty> for SampleDur<$ty> {
            #[inline]
            fn to_sample_rate(self) -> $ty {
                1.0 / self.0
            }

            #[inline]
            fn to_sample_dur(self) -> $ty {
                self.0
            }
        }
    };
}

impl_sample_rate_dur!(f32);
impl_sample_rate_dur!(f64);

impl<T: UnitScalar> From<Frequency<T, Hertz>> for SampleRate<T> {
    #[inline]
    fn from(value: Frequency<T, Hertz>) -> Self {
        Self::new(value)
    }
}

impl<T: UnitScalar> From<SampleRate<T>> for Frequency<T, Hertz> {
    #[inline]
    fn from(value: SampleRate<T>) -> Self {
        value.get()
    }
}

impl<T: UnitScalar, U: FrequencyUnit> Frequency<T, U> {
    #[inline]
    pub const fn new(value: T) -> Self {
        Self(value, PhantomData)
    }

    #[inline]
    pub const fn get(self) -> T {
        self.0
    }
}

impl<T: UnitScalar> Frequency<T, Hertz> {
    #[inline]
    pub const fn hertz(value: T) -> Self {
        Self::new(value)
    }

    /// Converts to a fractional MIDI note (`A4 = 69.0 = 440.0 Hz`), clamping non-positive inputs to `T::min_finite()`.
    #[inline]
    pub fn to_midi(self) -> MidiNote<T> {
        let ratio = (self.0 / T::from_f64(DEFAULT_A4_HZ)).log2();
        let note = T::from_f64(MIDI_A4) + T::from_f64(SEMITONES_PER_OCTAVE) * ratio;
        MidiNote(note.max(T::min_finite()))
    }

    #[inline]
    pub fn to_cycles_per_sample<P: SampleTiming<T>>(
        self,
        timing: P,
    ) -> Frequency<T, CyclesPerSample> {
        Frequency::new(self.0 * timing.to_sample_dur())
    }

    #[inline]
    pub fn to_radians_per_sample<P: SampleTiming<T>>(
        self,
        timing: P,
    ) -> Frequency<T, RadiansPerSample> {
        Frequency::new(T::from_f64(TAU) * self.0 * timing.to_sample_dur())
    }
}

impl<T: UnitScalar> Frequency<T, CyclesPerSample> {
    #[inline]
    pub const fn cycles_per_sample(value: T) -> Self {
        Self::new(value)
    }

    #[inline]
    pub fn from_hertz<P: SampleTiming<T>>(freq: Frequency<T, Hertz>, timing: P) -> Self {
        freq.to_cycles_per_sample(timing)
    }

    #[inline]
    pub fn to_hertz<P: SampleTiming<T>>(self, timing: P) -> Frequency<T, Hertz> {
        Frequency::new(self.0 * timing.to_sample_rate())
    }

    #[inline]
    pub fn to_radians_per_sample(self) -> Frequency<T, RadiansPerSample> {
        Frequency::new(self.0 * T::from_f64(TAU))
    }
}

impl<T: UnitScalar> Frequency<T, RadiansPerSample> {
    #[inline]
    pub const fn radians_per_sample(value: T) -> Self {
        Self::new(value)
    }

    #[inline]
    pub fn from_hertz<P: SampleTiming<T>>(freq: Frequency<T, Hertz>, timing: P) -> Self {
        freq.to_radians_per_sample(timing)
    }

    #[inline]
    pub fn to_hertz<P: SampleTiming<T>>(self, timing: P) -> Frequency<T, Hertz> {
        Frequency::new(self.0 * timing.to_sample_rate() * T::from_f64(INV_TAU))
    }

    #[inline]
    pub fn to_cycles_per_sample(self) -> Frequency<T, CyclesPerSample> {
        Frequency::new(self.0 * T::from_f64(INV_TAU))
    }
}

impl<T> MidiNote<T> {
    #[inline]
    pub const fn new(value: T) -> Self {
        Self(value)
    }
}

impl<T: Copy> MidiNote<T> {
    #[inline]
    pub const fn get(self) -> T {
        self.0
    }
}

impl<T: UnitScalar> MidiNote<T> {
    #[inline]
    pub fn to_frequency(self) -> Frequency<T, Hertz> {
        let exponent = (self.0 - T::from_f64(MIDI_A4)) * T::from_f64(INV_SEMITONES_PER_OCTAVE);
        Frequency::hertz(T::from_f64(DEFAULT_A4_HZ) * exponent.exp2())
    }
}

impl MidiNote<u8> {
    #[inline]
    pub fn to_frequency<T: UnitScalar>(self) -> Frequency<T, Hertz> {
        let exponent = (T::from_f64(self.0 as f64) - T::from_f64(MIDI_A4))
            * T::from_f64(INV_SEMITONES_PER_OCTAVE);
        Frequency::hertz(T::from_f64(DEFAULT_A4_HZ) * exponent.exp2())
    }

    fn transposed(self, delta: i32) -> Self {
        Self((self.0 as i32 + delta).clamp(0, 127) as u8)
    }
}

impl<T> Semitones<T> {
    #[inline]
    pub const fn new(value: T) -> Self {
        Self(value)
    }
}

impl<T: Copy> Semitones<T> {
    #[inline]
    pub const fn get(self) -> T {
        self.0
    }
}

impl<T: UnitScalar> Semitones<T> {
    #[inline]
    pub fn to_ratio(self) -> Ratio<T> {
        Ratio((self.0 * T::from_f64(INV_SEMITONES_PER_OCTAVE)).exp2())
    }

    #[inline]
    pub fn from_ratio(ratio: Ratio<T>) -> Self {
        ratio.to_semitones()
    }
}

impl<T: UnitScalar> Cents<T> {
    #[inline]
    pub const fn new(value: T) -> Self {
        Self(value)
    }

    #[inline]
    pub const fn get(self) -> T {
        self.0
    }

    #[inline]
    pub fn to_semitones(self) -> Semitones<T> {
        Semitones(self.0 * T::from_f64(INV_CENTS_PER_SEMITONE))
    }

    #[inline]
    pub fn from_semitones(semitones: Semitones<T>) -> Self {
        Self(semitones.0 * T::from_f64(CENTS_PER_SEMITONE))
    }

    #[inline]
    pub fn to_ratio(self) -> Ratio<T> {
        Ratio((self.0 * T::from_f64(INV_CENTS_PER_OCTAVE)).exp2())
    }

    #[inline]
    pub fn from_ratio(ratio: Ratio<T>) -> Self {
        Self((T::from_f64(CENTS_PER_OCTAVE) * ratio.0.log2()).max(T::min_finite()))
    }
}

impl<T: UnitScalar> Octave<T> {
    #[inline]
    pub const fn new(value: T) -> Self {
        Self(value)
    }

    #[inline]
    pub const fn get(self) -> T {
        self.0
    }

    #[inline]
    pub fn to_semitones(self) -> Semitones<T> {
        Semitones(self.0 * T::from_f64(SEMITONES_PER_OCTAVE))
    }

    #[inline]
    pub fn from_semitones(semitones: Semitones<T>) -> Self {
        Self(semitones.0 * T::from_f64(INV_SEMITONES_PER_OCTAVE))
    }

    #[inline]
    pub fn to_ratio(self) -> Ratio<T> {
        Ratio(self.0.exp2())
    }

    /// Converts from a frequency ratio, clamping non-positive inputs to `T::min_finite()`.
    #[inline]
    pub fn from_ratio(ratio: Ratio<T>) -> Self {
        Self(ratio.0.log2().max(T::min_finite()))
    }
}

impl<T: UnitScalar> Ratio<T> {
    #[inline]
    pub const fn new(value: T) -> Self {
        Self(value)
    }

    #[inline]
    pub const fn get(self) -> T {
        self.0
    }

    #[inline]
    pub fn unity() -> Self {
        Self(T::from_f64(1.0))
    }

    /// Converts to semitones, clamping non-positive inputs to `T::min_finite()`.
    #[inline]
    pub fn to_semitones(self) -> Semitones<T> {
        Semitones((T::from_f64(SEMITONES_PER_OCTAVE) * self.0.log2()).max(T::min_finite()))
    }

    #[inline]
    pub fn from_semitones(semitones: Semitones<T>) -> Self {
        semitones.to_ratio()
    }
}

impl<T: UnitScalar> From<MidiNote<T>> for Frequency<T, Hertz> {
    #[inline]
    fn from(value: MidiNote<T>) -> Self {
        value.to_frequency()
    }
}

impl<T: UnitScalar> From<Frequency<T, Hertz>> for MidiNote<T> {
    #[inline]
    fn from(value: Frequency<T, Hertz>) -> Self {
        value.to_midi()
    }
}

impl<T: UnitScalar> From<Frequency<T, CyclesPerSample>> for Frequency<T, RadiansPerSample> {
    #[inline]
    fn from(value: Frequency<T, CyclesPerSample>) -> Self {
        value.to_radians_per_sample()
    }
}

impl<T: UnitScalar> From<Frequency<T, RadiansPerSample>> for Frequency<T, CyclesPerSample> {
    #[inline]
    fn from(value: Frequency<T, RadiansPerSample>) -> Self {
        value.to_cycles_per_sample()
    }
}

impl<T: UnitScalar> From<Semitones<T>> for Ratio<T> {
    #[inline]
    fn from(value: Semitones<T>) -> Self {
        value.to_ratio()
    }
}

impl<T: UnitScalar> From<Ratio<T>> for Semitones<T> {
    #[inline]
    fn from(value: Ratio<T>) -> Self {
        value.to_semitones()
    }
}

impl<T: UnitScalar> From<Semitones<T>> for Cents<T> {
    #[inline]
    fn from(value: Semitones<T>) -> Self {
        Self::from_semitones(value)
    }
}

impl<T: UnitScalar> From<Cents<T>> for Semitones<T> {
    #[inline]
    fn from(value: Cents<T>) -> Self {
        value.to_semitones()
    }
}

impl<T: UnitScalar> From<Ratio<T>> for Cents<T> {
    #[inline]
    fn from(value: Ratio<T>) -> Self {
        Self::from_ratio(value)
    }
}

impl<T: UnitScalar> From<Cents<T>> for Ratio<T> {
    #[inline]
    fn from(value: Cents<T>) -> Self {
        value.to_ratio()
    }
}

impl<T: UnitScalar> From<Semitones<T>> for Octave<T> {
    #[inline]
    fn from(value: Semitones<T>) -> Self {
        Self::from_semitones(value)
    }
}

impl<T: UnitScalar> From<Octave<T>> for Semitones<T> {
    #[inline]
    fn from(value: Octave<T>) -> Self {
        value.to_semitones()
    }
}

impl<T: UnitScalar> From<Ratio<T>> for Octave<T> {
    #[inline]
    fn from(value: Ratio<T>) -> Self {
        Self::from_ratio(value)
    }
}

impl<T: UnitScalar> From<Octave<T>> for Ratio<T> {
    #[inline]
    fn from(value: Octave<T>) -> Self {
        value.to_ratio()
    }
}

impl<T: UnitScalar> From<Cents<T>> for Octave<T> {
    #[inline]
    fn from(value: Cents<T>) -> Self {
        Self(value.0 * T::from_f64(INV_CENTS_PER_OCTAVE))
    }
}

impl<T: UnitScalar> From<Octave<T>> for Cents<T> {
    #[inline]
    fn from(value: Octave<T>) -> Self {
        Self(value.0 * T::from_f64(CENTS_PER_OCTAVE))
    }
}

impl<T: UnitScalar> From<MidiNote<u8>> for MidiNote<T> {
    #[inline]
    fn from(value: MidiNote<u8>) -> Self {
        Self(T::from_f64(value.0 as f64))
    }
}

impl<T: UnitScalar> From<MidiNote<u8>> for Frequency<T, Hertz> {
    #[inline]
    fn from(value: MidiNote<u8>) -> Self {
        value.to_frequency()
    }
}

impl<T: UnitScalar> From<Semitones<i16>> for Semitones<T> {
    #[inline]
    fn from(value: Semitones<i16>) -> Self {
        Self(T::from_f64(value.0 as f64))
    }
}

impl<T: UnitScalar, U: FrequencyUnit> Add for Frequency<T, U> {
    type Output = Self;

    #[inline]
    fn add(self, rhs: Self) -> Self::Output {
        Self::new(self.0 + rhs.0)
    }
}

impl<T: UnitScalar, U: FrequencyUnit> AddAssign for Frequency<T, U> {
    #[inline]
    fn add_assign(&mut self, rhs: Self) {
        self.0 = self.0 + rhs.0;
    }
}

impl<T: UnitScalar, U: FrequencyUnit> Sub for Frequency<T, U> {
    type Output = Self;

    #[inline]
    fn sub(self, rhs: Self) -> Self::Output {
        Self::new(self.0 - rhs.0)
    }
}

impl<T: UnitScalar, U: FrequencyUnit> SubAssign for Frequency<T, U> {
    #[inline]
    fn sub_assign(&mut self, rhs: Self) {
        self.0 = self.0 - rhs.0;
    }
}

impl<T: UnitScalar, U: FrequencyUnit> Div for Frequency<T, U> {
    type Output = Ratio<T>;

    #[inline]
    fn div(self, rhs: Self) -> Self::Output {
        Ratio(self.0 / rhs.0)
    }
}

impl<T: UnitScalar, U: FrequencyUnit> Mul<T> for Frequency<T, U> {
    type Output = Self;

    #[inline]
    fn mul(self, rhs: T) -> Self::Output {
        Self::new(self.0 * rhs)
    }
}

impl<T: UnitScalar, U: FrequencyUnit> MulAssign<T> for Frequency<T, U> {
    #[inline]
    fn mul_assign(&mut self, rhs: T) {
        self.0 = self.0 * rhs;
    }
}

impl<T: UnitScalar, U: FrequencyUnit> Div<T> for Frequency<T, U> {
    type Output = Self;

    #[inline]
    fn div(self, rhs: T) -> Self::Output {
        Self::new(self.0 / rhs)
    }
}

impl<T: UnitScalar, U: FrequencyUnit> DivAssign<T> for Frequency<T, U> {
    #[inline]
    fn div_assign(&mut self, rhs: T) {
        self.0 = self.0 / rhs;
    }
}

impl<T: UnitScalar, U: FrequencyUnit> Mul<Ratio<T>> for Frequency<T, U> {
    type Output = Self;

    #[inline]
    fn mul(self, rhs: Ratio<T>) -> Self::Output {
        Self::new(self.0 * rhs.0)
    }
}

impl<T: UnitScalar, U: FrequencyUnit> MulAssign<Ratio<T>> for Frequency<T, U> {
    #[inline]
    fn mul_assign(&mut self, rhs: Ratio<T>) {
        self.0 = self.0 * rhs.0;
    }
}

impl<T: UnitScalar, U: FrequencyUnit> Div<Ratio<T>> for Frequency<T, U> {
    type Output = Self;

    #[inline]
    fn div(self, rhs: Ratio<T>) -> Self::Output {
        Self::new(self.0 / rhs.0)
    }
}

impl<T: UnitScalar, U: FrequencyUnit> DivAssign<Ratio<T>> for Frequency<T, U> {
    #[inline]
    fn div_assign(&mut self, rhs: Ratio<T>) {
        self.0 = self.0 / rhs.0;
    }
}

impl<T: UnitScalar> Sub for MidiNote<T> {
    type Output = Semitones<T>;

    #[inline]
    fn sub(self, rhs: Self) -> Self::Output {
        Semitones(self.0 - rhs.0)
    }
}

impl<T: UnitScalar> Sub<Frequency<T, Hertz>> for MidiNote<T> {
    type Output = Semitones<T>;

    #[inline]
    fn sub(self, rhs: Frequency<T, Hertz>) -> Self::Output {
        self - rhs.to_midi()
    }
}

impl<T: UnitScalar> Sub<MidiNote<T>> for Frequency<T, Hertz> {
    type Output = Semitones<T>;

    #[inline]
    fn sub(self, rhs: MidiNote<T>) -> Self::Output {
        self.to_midi() - rhs
    }
}

macro_rules! impl_midi_transpose {
    ($interval:ident, $to_st:expr) => {
        impl<T: UnitScalar> Add<$interval<T>> for MidiNote<T> {
            type Output = Self;

            #[inline]
            fn add(self, rhs: $interval<T>) -> Self::Output {
                Self(self.0 + $to_st(rhs).0)
            }
        }

        impl<T: UnitScalar> AddAssign<$interval<T>> for MidiNote<T> {
            #[inline]
            fn add_assign(&mut self, rhs: $interval<T>) {
                self.0 = self.0 + $to_st(rhs).0;
            }
        }

        impl<T: UnitScalar> Sub<$interval<T>> for MidiNote<T> {
            type Output = Self;

            #[inline]
            fn sub(self, rhs: $interval<T>) -> Self::Output {
                Self(self.0 - $to_st(rhs).0)
            }
        }

        impl<T: UnitScalar> SubAssign<$interval<T>> for MidiNote<T> {
            #[inline]
            fn sub_assign(&mut self, rhs: $interval<T>) {
                self.0 = self.0 - $to_st(rhs).0;
            }
        }
    };
}

impl_midi_transpose!(Semitones, |x: Semitones<T>| x);
impl_midi_transpose!(Cents, |x: Cents<T>| x.to_semitones());
impl_midi_transpose!(Octave, |x: Octave<T>| x.to_semitones());
impl_midi_transpose!(Ratio, |x: Ratio<T>| x.to_semitones());

impl Sub for MidiNote<u8> {
    type Output = Semitones<i16>;

    #[inline]
    fn sub(self, rhs: Self) -> Self::Output {
        Semitones(self.0 as i16 - rhs.0 as i16)
    }
}

impl Add<Semitones<i16>> for MidiNote<u8> {
    type Output = Self;

    #[inline]
    fn add(self, rhs: Semitones<i16>) -> Self::Output {
        self.transposed(rhs.0 as i32)
    }
}

impl AddAssign<Semitones<i16>> for MidiNote<u8> {
    #[inline]
    fn add_assign(&mut self, rhs: Semitones<i16>) {
        *self = self.transposed(rhs.0 as i32);
    }
}

impl Sub<Semitones<i16>> for MidiNote<u8> {
    type Output = Self;

    #[inline]
    fn sub(self, rhs: Semitones<i16>) -> Self::Output {
        self.transposed(-(rhs.0 as i32))
    }
}

impl SubAssign<Semitones<i16>> for MidiNote<u8> {
    #[inline]
    fn sub_assign(&mut self, rhs: Semitones<i16>) {
        *self = self.transposed(-(rhs.0 as i32));
    }
}

impl Add for Semitones<i16> {
    type Output = Self;

    #[inline]
    fn add(self, rhs: Self) -> Self::Output {
        Self(self.0.saturating_add(rhs.0))
    }
}

impl AddAssign for Semitones<i16> {
    #[inline]
    fn add_assign(&mut self, rhs: Self) {
        self.0 = self.0.saturating_add(rhs.0);
    }
}

impl Sub for Semitones<i16> {
    type Output = Self;

    #[inline]
    fn sub(self, rhs: Self) -> Self::Output {
        Self(self.0.saturating_sub(rhs.0))
    }
}

impl SubAssign for Semitones<i16> {
    #[inline]
    fn sub_assign(&mut self, rhs: Self) {
        self.0 = self.0.saturating_sub(rhs.0);
    }
}

impl Neg for Semitones<i16> {
    type Output = Self;

    #[inline]
    fn neg(self) -> Self::Output {
        Self(self.0.saturating_neg())
    }
}

macro_rules! impl_freq_transpose {
    ($interval:ident) => {
        impl<T: UnitScalar, U: FrequencyUnit> Add<$interval<T>> for Frequency<T, U> {
            type Output = Self;

            #[allow(
                clippy::suspicious_arithmetic_impl,
                reason = "frequency transpose multiplies by interval ratio"
            )]
            #[inline]
            fn add(self, rhs: $interval<T>) -> Self::Output {
                self * rhs.to_ratio()
            }
        }

        impl<T: UnitScalar, U: FrequencyUnit> AddAssign<$interval<T>> for Frequency<T, U> {
            #[allow(
                clippy::suspicious_op_assign_impl,
                reason = "frequency transpose multiplies by interval ratio"
            )]
            #[inline]
            fn add_assign(&mut self, rhs: $interval<T>) {
                *self *= rhs.to_ratio();
            }
        }

        impl<T: UnitScalar, U: FrequencyUnit> Sub<$interval<T>> for Frequency<T, U> {
            type Output = Self;

            #[allow(
                clippy::suspicious_arithmetic_impl,
                reason = "frequency transpose divides by interval ratio"
            )]
            #[inline]
            fn sub(self, rhs: $interval<T>) -> Self::Output {
                self / rhs.to_ratio()
            }
        }

        impl<T: UnitScalar, U: FrequencyUnit> SubAssign<$interval<T>> for Frequency<T, U> {
            #[allow(
                clippy::suspicious_op_assign_impl,
                reason = "frequency transpose divides by interval ratio"
            )]
            #[inline]
            fn sub_assign(&mut self, rhs: $interval<T>) {
                *self /= rhs.to_ratio();
            }
        }
    };
}

impl_freq_transpose!(Semitones);
impl_freq_transpose!(Cents);
impl_freq_transpose!(Octave);

macro_rules! impl_interval_ops {
    ($ty:ident) => {
        impl<T: UnitScalar> Add for $ty<T> {
            type Output = Self;

            #[inline]
            fn add(self, rhs: Self) -> Self::Output {
                Self(self.0 + rhs.0)
            }
        }

        impl<T: UnitScalar> AddAssign for $ty<T> {
            #[inline]
            fn add_assign(&mut self, rhs: Self) {
                self.0 = self.0 + rhs.0;
            }
        }

        impl<T: UnitScalar> Sub for $ty<T> {
            type Output = Self;

            #[inline]
            fn sub(self, rhs: Self) -> Self::Output {
                Self(self.0 - rhs.0)
            }
        }

        impl<T: UnitScalar> SubAssign for $ty<T> {
            #[inline]
            fn sub_assign(&mut self, rhs: Self) {
                self.0 = self.0 - rhs.0;
            }
        }

        impl<T: UnitScalar> Neg for $ty<T> {
            type Output = Self;

            #[inline]
            fn neg(self) -> Self::Output {
                Self(-self.0)
            }
        }

        impl<T: UnitScalar> Mul<T> for $ty<T> {
            type Output = Self;

            #[inline]
            fn mul(self, rhs: T) -> Self::Output {
                Self(self.0 * rhs)
            }
        }

        impl<T: UnitScalar> MulAssign<T> for $ty<T> {
            #[inline]
            fn mul_assign(&mut self, rhs: T) {
                self.0 = self.0 * rhs;
            }
        }

        impl<T: UnitScalar> Div<T> for $ty<T> {
            type Output = Self;

            #[inline]
            fn div(self, rhs: T) -> Self::Output {
                Self(self.0 / rhs)
            }
        }

        impl<T: UnitScalar> DivAssign<T> for $ty<T> {
            #[inline]
            fn div_assign(&mut self, rhs: T) {
                self.0 = self.0 / rhs;
            }
        }
    };
}

macro_rules! impl_mixed_interval_ops {
    ($lhs:ident, $rhs:ident) => {
        impl<T: UnitScalar> Add<$rhs<T>> for $lhs<T> {
            type Output = Self;

            #[inline]
            fn add(self, rhs: $rhs<T>) -> Self::Output {
                self + Self::from(rhs)
            }
        }

        impl<T: UnitScalar> AddAssign<$rhs<T>> for $lhs<T> {
            #[inline]
            fn add_assign(&mut self, rhs: $rhs<T>) {
                *self += Self::from(rhs);
            }
        }

        impl<T: UnitScalar> Sub<$rhs<T>> for $lhs<T> {
            type Output = Self;

            #[inline]
            fn sub(self, rhs: $rhs<T>) -> Self::Output {
                self - Self::from(rhs)
            }
        }

        impl<T: UnitScalar> SubAssign<$rhs<T>> for $lhs<T> {
            #[inline]
            fn sub_assign(&mut self, rhs: $rhs<T>) {
                *self -= Self::from(rhs);
            }
        }
    };
}

impl_interval_ops!(Semitones);
impl_interval_ops!(Cents);
impl_interval_ops!(Octave);

impl_mixed_interval_ops!(Semitones, Cents);
impl_mixed_interval_ops!(Semitones, Octave);
impl_mixed_interval_ops!(Cents, Semitones);
impl_mixed_interval_ops!(Cents, Octave);
impl_mixed_interval_ops!(Octave, Semitones);
impl_mixed_interval_ops!(Octave, Cents);

impl<T: UnitScalar> Mul<T> for Ratio<T> {
    type Output = Self;

    #[inline]
    fn mul(self, rhs: T) -> Self::Output {
        Self(self.0 * rhs)
    }
}

impl<T: UnitScalar> MulAssign<T> for Ratio<T> {
    #[inline]
    fn mul_assign(&mut self, rhs: T) {
        self.0 = self.0 * rhs;
    }
}

impl<T: UnitScalar> Div<T> for Ratio<T> {
    type Output = Self;

    #[inline]
    fn div(self, rhs: T) -> Self::Output {
        Self(self.0 / rhs)
    }
}

impl<T: UnitScalar> DivAssign<T> for Ratio<T> {
    #[inline]
    fn div_assign(&mut self, rhs: T) {
        self.0 = self.0 / rhs;
    }
}

impl<T: UnitScalar> Mul for Ratio<T> {
    type Output = Self;

    #[inline]
    fn mul(self, rhs: Self) -> Self::Output {
        Self(self.0 * rhs.0)
    }
}

impl<T: UnitScalar> MulAssign for Ratio<T> {
    #[inline]
    fn mul_assign(&mut self, rhs: Self) {
        self.0 = self.0 * rhs.0;
    }
}

impl<T: UnitScalar> Div for Ratio<T> {
    type Output = Self;

    #[inline]
    fn div(self, rhs: Self) -> Self::Output {
        Self(self.0 / rhs.0)
    }
}

impl<T: UnitScalar> DivAssign for Ratio<T> {
    #[inline]
    fn div_assign(&mut self, rhs: Self) {
        self.0 = self.0 / rhs.0;
    }
}

/// ```compile_fail
/// use nova_sonometry::Frequency;
/// let f = Frequency::hertz(440.0_f64);
/// let _ = f * f;
/// ```
///
/// ```compile_fail
/// use nova_sonometry::MidiNote;
/// let _: MidiNote<u8> = MidiNote::new(69.0_f64).into();
/// ```
///
/// ```compile_fail
/// use nova_sonometry::Semitones;
/// let _: Semitones<i16> = Semitones::new(12.0_f64).into();
/// ```
///
/// ```compile_fail
/// use nova_sonometry::MidiNote;
/// let _ = MidiNote::new(69u8) + 12_i16;
/// ```
///
/// ```compile_fail
/// use nova_sonometry::Semitones;
/// let _ = Semitones::new(12_i16) * 2_i16;
/// ```
///
/// ```compile_fail
/// use nova_sonometry::Frequency;
/// let _ = Frequency::hertz(440.0_f64).to_cycles_per_sample(Frequency::hertz(48_000.0_f64));
/// ```
#[cfg(doctest)]
mod compile_fail_examples {}

#[cfg(test)]
mod tests {
    use core::f64::consts::{FRAC_PI_2, PI};

    use super::{
        Cents, CyclesPerSample, Frequency, MidiNote, Octave, RadiansPerSample, Ratio, SampleDur,
        SampleRate, Semitones,
    };

    fn assert_close_f32(a: f32, b: f32, eps: f32) {
        assert!((a - b).abs() <= eps, "expected {b}, got {a} (eps {eps})");
    }

    fn assert_close_f64(a: f64, b: f64, eps: f64) {
        assert!((a - b).abs() <= eps, "expected {b}, got {a} (eps {eps})");
    }

    #[test]
    fn midi_frequency_references_f32() {
        assert_close_f32(MidiNote::new(69.0_f32).to_frequency().get(), 440.0, 1e-4);
        assert_close_f32(MidiNote::new(57.0_f32).to_frequency().get(), 220.0, 1e-4);
        assert_close_f32(MidiNote::new(81.0_f32).to_frequency().get(), 880.0, 1e-3);
        assert_close_f32(MidiNote::new(60.0_f32).to_frequency().get(), 261.6256, 1e-3);
        assert_close_f32(MidiNote::new(0.0_f32).to_frequency().get(), 8.1758, 1e-3);
        assert_close_f32(Frequency::hertz(440.0_f32).to_midi().get(), 69.0, 1e-5);
        assert_close_f32(
            MidiNote::new(69.5_f32).to_frequency().to_midi().get(),
            69.5,
            1e-4,
        );
    }

    #[test]
    fn semitones_and_ratio() {
        assert_eq!(
            MidiNote::new(72.0_f64) - MidiNote::new(60.0),
            Semitones::new(12.0)
        );
        assert_eq!(
            MidiNote::new(60.0_f64) + Semitones::new(7.0),
            MidiNote::new(67.0)
        );
        assert_eq!(
            MidiNote::new(67.0_f64) - Semitones::new(7.0),
            MidiNote::new(60.0)
        );

        assert_close_f64(Semitones::new(0.0_f64).to_ratio().get(), 1.0, 1e-12);
        assert_close_f64(Semitones::new(12.0_f64).to_ratio().get(), 2.0, 1e-12);
        assert_close_f64(Semitones::new(-12.0_f64).to_ratio().get(), 0.5, 1e-12);
        assert_close_f64(
            Semitones::new(7.0_f64).to_ratio().get(),
            1.498_307_076_876_681_5,
            1e-12,
        );
        assert_close_f64(Ratio::new(2.0_f64).to_semitones().get(), 12.0, 1e-12);
        assert_close_f64(
            Semitones::from_ratio(Ratio::from_semitones(Semitones::new(5.5_f64))).get(),
            5.5,
            1e-12,
        );
        assert_close_f64(
            Ratio::from(Semitones::from(Ratio::new(3.0_f64))).get(),
            3.0,
            1e-12,
        );
    }

    #[test]
    fn mixed_pitch_and_interval_ops() {
        let a4_note = MidiNote::new(69.0_f64);
        let a5_freq = Frequency::hertz(880.0_f64);
        assert_close_f64((a5_freq - a4_note).get(), 12.0, 1e-12);
        assert_close_f64((a4_note - a5_freq).get(), -12.0, 1e-12);

        assert_close_f64((a4_note + Octave::new(1.0)).get(), 81.0, 1e-12);
        assert_close_f64((a4_note - Octave::new(1.0)).get(), 57.0, 1e-12);
        assert_close_f64((a4_note + Ratio::new(2.0)).get(), 81.0, 1e-12);
        assert_close_f64((a4_note - Ratio::new(2.0)).get(), 57.0, 1e-12);

        let a4_freq = Frequency::hertz(440.0_f64);
        assert_close_f64((a4_freq + Semitones::new(12.0)).get(), 880.0, 1e-11);
        assert_close_f64((a4_freq - Semitones::new(12.0)).get(), 220.0, 1e-11);
        assert_close_f64((a4_freq + Octave::new(1.0)).get(), 880.0, 1e-11);
        assert_close_f64((a4_freq - Cents::new(1200.0)).get(), 220.0, 1e-11);

        assert_close_f64(
            (Semitones::new(1.0_f64) + Cents::new(50.0)).get(),
            1.5,
            1e-12,
        );
        assert_close_f64(
            (Semitones::new(0.0_f64) + Octave::new(1.0)).get(),
            12.0,
            1e-12,
        );
        assert_close_f64(
            (Cents::new(50.0_f64) + Semitones::new(1.0)).get(),
            150.0,
            1e-12,
        );
        assert_close_f64((Cents::new(0.0_f64) + Octave::new(0.5)).get(), 600.0, 1e-12);
        assert_close_f64(
            (Octave::new(1.0_f64) + Semitones::new(6.0)).get(),
            1.5,
            1e-12,
        );
        assert_close_f64((Octave::new(1.0_f64) - Cents::new(600.0)).get(), 0.5, 1e-12);
    }

    #[test]
    fn avoids_neg_infinity_and_nan() {
        assert_eq!(Frequency::hertz(0.0_f32).to_midi(), MidiNote::new(f32::MIN));
        assert_eq!(
            Frequency::hertz(-10.0_f32).to_midi(),
            MidiNote::new(f32::MIN)
        );
        assert_eq!(Ratio::new(0.0_f32).to_semitones(), Semitones::new(f32::MIN));
        assert_eq!(
            Ratio::new(-2.0_f32).to_semitones(),
            Semitones::new(f32::MIN)
        );

        assert_eq!(Frequency::hertz(0.0_f64).to_midi(), MidiNote::new(f64::MIN));
        assert_eq!(
            Frequency::hertz(-10.0_f64).to_midi(),
            MidiNote::new(f64::MIN)
        );
        assert_eq!(Ratio::new(0.0_f64).to_semitones(), Semitones::new(f64::MIN));
        assert_eq!(
            Ratio::new(-2.0_f64).to_semitones(),
            Semitones::new(f64::MIN)
        );
    }

    #[test]
    fn cycles_and_radians_per_sample() {
        for &sr_hz in &[44_100.0_f64, 48_000.0, 96_000.0] {
            let sr = SampleRate::new(Frequency::hertz(sr_hz));
            assert_close_f64(
                Frequency::hertz(0.0).to_cycles_per_sample(sr).get(),
                0.0,
                1e-12,
            );
            assert_close_f64(
                Frequency::hertz(sr_hz / 2.0).to_cycles_per_sample(sr).get(),
                0.5,
                1e-12,
            );
            assert_close_f64(
                Frequency::hertz(sr_hz / 4.0).to_cycles_per_sample(sr).get(),
                0.25,
                1e-12,
            );

            assert_close_f64(
                Frequency::hertz(0.0).to_radians_per_sample(sr).get(),
                0.0,
                1e-12,
            );
            assert_close_f64(
                Frequency::hertz(sr_hz / 2.0)
                    .to_radians_per_sample(sr)
                    .get(),
                PI,
                1e-12,
            );
            assert_close_f64(
                Frequency::hertz(sr_hz / 4.0)
                    .to_radians_per_sample(sr)
                    .get(),
                FRAC_PI_2,
                1e-12,
            );

            let freq = Frequency::hertz(440.0);
            let cps = Frequency::<f64, CyclesPerSample>::from_hertz(freq, sr);
            let rad = Frequency::<f64, RadiansPerSample>::from_hertz(freq, sr);
            assert_close_f64(cps.to_hertz(sr).get(), freq.get(), 1e-11);
            assert_close_f64(rad.to_hertz(sr).get(), freq.get(), 1e-11);

            let dur = SampleDur::<f64>::new(1.0 / sr_hz);
            assert_close_f64(
                Frequency::hertz(sr_hz / 2.0)
                    .to_cycles_per_sample(dur)
                    .get(),
                0.5,
                1e-12,
            );
            assert_close_f64(
                Frequency::hertz(sr_hz / 2.0)
                    .to_radians_per_sample(dur)
                    .get(),
                PI,
                1e-12,
            );
            assert_close_f64(cps.to_hertz(dur).get(), freq.get(), 1e-11);
            assert_close_f64(rad.to_hertz(dur).get(), freq.get(), 1e-11);
            assert_close_f64(
                Frequency::<f64, RadiansPerSample>::from(cps).get(),
                rad.get(),
                1e-12,
            );
            assert_close_f64(
                Frequency::<f64, CyclesPerSample>::from(rad).get(),
                cps.get(),
                1e-12,
            );
        }
    }

    #[test]
    fn arithmetic_ops() {
        let mut freq = Frequency::hertz(440.0_f64);
        freq *= Ratio::new(2.0);
        assert_close_f64(freq.get(), 880.0, 1e-12);
        freq /= Ratio::new(4.0);
        assert_close_f64(freq.get(), 220.0, 1e-12);
        assert_close_f64(
            (Frequency::hertz(880.0_f64) / Frequency::hertz(440.0)).get(),
            2.0,
            1e-12,
        );
        assert_close_f64(
            (Frequency::hertz(440.0_f64) * Ratio::new(1.5)).get(),
            660.0,
            1e-12,
        );
        assert_close_f64(
            (Frequency::hertz(660.0_f64) / Ratio::new(1.5)).get(),
            440.0,
            1e-12,
        );
        assert_close_f64(
            (Frequency::hertz(440.0_f64) + Frequency::hertz(2.0)).get(),
            442.0,
            1e-12,
        );
        assert_close_f64(
            (Frequency::hertz(442.0_f64) - Frequency::hertz(2.0)).get(),
            440.0,
            1e-12,
        );

        assert_close_f64((Frequency::hertz(440.0_f64) * 2.0).get(), 880.0, 1e-12);
        assert_close_f64((Frequency::hertz(880.0_f64) / 2.0).get(), 440.0, 1e-12);
        assert_close_f64(
            (Frequency::cycles_per_sample(0.25_f64) * 2.0).get(),
            0.5,
            1e-12,
        );
        let mut freq_scaled = Frequency::radians_per_sample(1.5_f64);
        freq_scaled *= 2.0;
        freq_scaled /= 3.0;
        assert_close_f64(freq_scaled.get(), 1.0, 1e-12);

        let mut ratio = Ratio::unity();
        ratio *= Ratio::new(2.0);
        assert_close_f64(ratio.get(), 2.0, 1e-12);
        ratio /= Ratio::new(4.0);
        assert_close_f64(ratio.get(), 0.5, 1e-12);
        assert_close_f64((Ratio::new(1.5_f64) * 2.0).get(), 3.0, 1e-12);
        assert_close_f64((Ratio::new(3.0_f64) / 2.0).get(), 1.5, 1e-12);
        ratio *= 2.0;
        ratio /= 4.0;
        assert_close_f64(ratio.get(), 0.25, 1e-12);

        let mut note = MidiNote::new(60.0_f64);
        note += Semitones::new(12.0);
        assert_close_f64(note.get(), 72.0, 1e-12);
        note -= Semitones::new(5.0);
        assert_close_f64(note.get(), 67.0, 1e-12);

        let mut st = Semitones::new(3.0_f64);
        st += Semitones::new(4.0);
        assert_close_f64(st.get(), 7.0, 1e-12);
        st -= Semitones::new(2.0);
        assert_close_f64(st.get(), 5.0, 1e-12);
        st *= 2.0;
        assert_close_f64(st.get(), 10.0, 1e-12);
        st /= 2.0;
        assert_close_f64(st.get(), 5.0, 1e-12);
        assert_close_f64((-st).get(), -5.0, 1e-12);
    }

    #[test]
    fn cents_and_octave() {
        assert_close_f64(Cents::from(Semitones::new(7.0_f64)).get(), 700.0, 1e-12);
        assert_close_f64(Semitones::from(Cents::new(250.0_f64)).get(), 2.5, 1e-12);
        assert_close_f64(Cents::new(1200.0_f64).to_ratio().get(), 2.0, 1e-12);
        assert_close_f64(Cents::from_ratio(Ratio::new(2.0_f64)).get(), 1200.0, 1e-12);
        assert_eq!(Cents::from_ratio(Ratio::new(0.0_f32)), Cents::new(f32::MIN));
        assert_close_f64(
            (MidiNote::new(69.0_f64) + Cents::new(50.0)).get(),
            69.5,
            1e-12,
        );
        assert_close_f64(
            (MidiNote::new(69.0_f64) - Cents::new(50.0)).get(),
            68.5,
            1e-12,
        );

        let mut c = Cents::new(100.0_f64);
        c += Cents::new(50.0);
        c -= Cents::new(25.0);
        c *= 2.0;
        c /= 5.0;
        assert_close_f64(c.get(), 50.0, 1e-12);
        assert_close_f64((-c).get(), -50.0, 1e-12);

        assert_close_f64(Octave::from(Semitones::new(24.0_f64)).get(), 2.0, 1e-12);
        assert_close_f64(Semitones::from(Octave::new(0.5_f64)).get(), 6.0, 1e-12);
        assert_close_f64(Octave::new(3.0_f64).to_ratio().get(), 8.0, 1e-12);
        assert_close_f64(Octave::from_ratio(Ratio::new(8.0_f64)).get(), 3.0, 1e-12);
        assert_eq!(
            Octave::from_ratio(Ratio::new(0.0_f64)),
            Octave::new(f64::MIN)
        );

        let mut oct = Octave::new(1.0_f64);
        oct += Octave::new(1.0);
        oct -= Octave::new(0.5);
        oct *= 2.0;
        oct /= 3.0;
        assert_close_f64(oct.get(), 1.0, 1e-12);
        assert_close_f64((-oct).get(), -1.0, 1e-12);
    }

    #[cfg(feature = "wide")]
    #[test]
    fn wide_simd_pitch() {
        use wide::{f32x4, f32x8, f64x2, f64x4};

        let notes4 = MidiNote::new(f32x4::from([57.0, 60.0, 69.0, 81.0]));
        let hz4 = notes4.to_frequency().get().to_array();
        assert_close_f32(hz4[0], 220.0, 1e-4);
        assert_close_f32(hz4[1], 261.6256, 1e-3);
        assert_close_f32(hz4[2], 440.0, 1e-4);
        assert_close_f32(hz4[3], 880.0, 1e-3);

        let hz_clamp = Frequency::hertz(f32x4::from([0.0, -5.0, 440.0, 880.0]))
            .to_midi()
            .get()
            .to_array();
        assert_eq!(hz_clamp[0], f32::MIN);
        assert_eq!(hz_clamp[1], f32::MIN);
        assert_close_f32(hz_clamp[2], 69.0, 1e-4);
        assert_close_f32(hz_clamp[3], 81.0, 1e-4);

        let ratios8 = Ratio::new(f32x8::from([0.0, -1.0, 0.5, 1.0, 2.0, 4.0, 8.0, 16.0]));
        let st8 = ratios8.to_semitones().get().to_array();
        assert_eq!(st8[0], f32::MIN);
        assert_eq!(st8[1], f32::MIN);
        assert_close_f32(st8[2], -12.0, 1e-4);
        assert_close_f32(st8[3], 0.0, 1e-5);
        assert_close_f32(st8[4], 12.0, 1e-4);
        assert_close_f32(st8[5], 24.0, 1e-4);
        assert_close_f32(st8[6], 36.0, 1e-4);
        assert_close_f32(st8[7], 48.0, 1e-4);

        let hz2 = Frequency::hertz(f64x2::from([0.0, 24_000.0]));
        let sr2 = SampleRate::new(Frequency::hertz(f64x2::splat(48_000.0)));
        let rad2 = hz2.to_radians_per_sample(sr2).get().to_array();
        assert_close_f64(rad2[0], 0.0, 1e-12);
        assert_close_f64(rad2[1], PI, 1e-12);

        let st4 = Semitones::new(f64x4::from([-12.0, 0.0, 12.0, 24.0]));
        let r4 = st4.to_ratio().get().to_array();
        assert_close_f64(r4[0], 0.5, 1e-12);
        assert_close_f64(r4[1], 1.0, 1e-12);
        assert_close_f64(r4[2], 2.0, 1e-12);
        assert_close_f64(r4[3], 4.0, 1e-12);
    }

    #[cfg(feature = "portable-simd")]
    #[test]
    fn portable_simd_pitch() {
        use core::simd::{f32x4, f64x2};

        let notes4 = MidiNote::new(f32x4::from_array([57.0, 60.0, 69.0, 81.0]));
        let hz4 = notes4.to_frequency().get().to_array();
        assert_close_f32(hz4[0], 220.0, 1e-4);
        assert_close_f32(hz4[1], 261.6256, 1e-3);
        assert_close_f32(hz4[2], 440.0, 1e-4);
        assert_close_f32(hz4[3], 880.0, 1e-3);

        let ratios2 = Ratio::new(f64x2::from_array([0.0, 2.0]));
        let st2 = ratios2.to_semitones().get().to_array();
        assert_eq!(st2[0], f64::MIN);
        assert_close_f64(st2[1], 12.0, 1e-12);
    }

    #[test]
    fn midi_note_u8_and_semitones_i16() {
        assert_eq!(MidiNote::new(69u8).get(), 69);
        assert_eq!(MidiNote::<u8>::default(), MidiNote::new(0));
        assert_eq!(Semitones::<i16>::default(), Semitones::new(0));

        assert_close_f32(MidiNote::new(69u8).to_frequency::<f32>().get(), 440.0, 1e-4);
        assert_close_f64(
            MidiNote::new(69u8).to_frequency::<f64>().get(),
            440.0,
            1e-12,
        );
        assert_close_f64(
            MidiNote::new(81u8).to_frequency::<f64>().get(),
            880.0,
            1e-11,
        );

        assert_eq!(MidiNote::<f32>::from(MidiNote::new(69u8)).get(), 69.0_f32);
        assert_close_f64(
            Frequency::<f64>::from(MidiNote::new(69u8)).get(),
            440.0,
            1e-12,
        );
        assert_eq!(
            Semitones::<f64>::from(Semitones::new(12_i16)).get(),
            12.0_f64
        );

        assert_eq!(
            MidiNote::new(81u8) - MidiNote::new(69u8),
            Semitones::new(12_i16)
        );
        assert_eq!(
            MidiNote::new(69u8) - MidiNote::new(81u8),
            Semitones::new(-12_i16)
        );
        assert_eq!(
            MidiNote::new(69u8) + Semitones::new(12_i16),
            MidiNote::new(81u8)
        );
        assert_eq!(
            MidiNote::new(69u8) - Semitones::new(12_i16),
            MidiNote::new(57u8)
        );

        let mut note = MidiNote::new(69u8);
        note += Semitones::new(12_i16);
        assert_eq!(note, MidiNote::new(81u8));
        note -= Semitones::new(12_i16);
        assert_eq!(note, MidiNote::new(69u8));

        assert_eq!(
            MidiNote::new(127u8) + Semitones::new(1_i16),
            MidiNote::new(127u8)
        );
        assert_eq!(
            MidiNote::new(0u8) - Semitones::new(1_i16),
            MidiNote::new(0u8)
        );
        assert_eq!(
            MidiNote::new(120u8) + Semitones::new(12_i16),
            MidiNote::new(127u8)
        );
        assert_eq!(
            MidiNote::new(5u8) - Semitones::new(12_i16),
            MidiNote::new(0u8)
        );

        let mut st = Semitones::new(12_i16);
        st += Semitones::new(1_i16);
        assert_eq!(st, Semitones::new(13_i16));
        st -= Semitones::new(3_i16);
        assert_eq!(st, Semitones::new(10_i16));
        assert_eq!(-st, Semitones::new(-10_i16));

        assert_eq!(
            Semitones::new(i16::MAX) + Semitones::new(1_i16),
            Semitones::new(i16::MAX)
        );
        assert_eq!(
            Semitones::new(i16::MIN) - Semitones::new(1_i16),
            Semitones::new(i16::MIN)
        );
        assert_eq!(-Semitones::new(i16::MIN), Semitones::new(i16::MAX));
    }

    #[test]
    fn sample_rate_and_sample_dur() {
        let sr = SampleRate::new(Frequency::hertz(48_000.0_f64));
        assert_eq!(sr.get(), Frequency::hertz(48_000.0_f64));
        assert_eq!(Frequency::from(sr), Frequency::hertz(48_000.0_f64));
        assert_eq!(SampleRate::from(Frequency::hertz(48_000.0_f64)), sr);

        let dur = sr.to_sample_dur();
        assert_close_f64(dur.get(), 1.0 / 48_000.0, 1e-15);
        assert_eq!(dur.to_sample_rate(), sr);
        assert_eq!(SampleDur::from(sr), dur);
        assert_eq!(SampleRate::from(dur), sr);
        assert_close_f64(
            SampleDur::<f64>::from_sample_rate(sr).get(),
            1.0 / 48_000.0,
            1e-15,
        );

        assert_eq!(SampleDur::<f64>::new(1.0 / 48_000.0).to_nanos(), 20_833);
        assert_eq!(SampleDur::<f64>::new(1.0 / 44_100.0).to_nanos(), 22_676);
        assert_eq!(SampleDur::<f32>::new(1.0 / 48_000.0).to_nanos(), 20_833);
        assert_close_f64(
            SampleDur::<f64>::from_nanos(20_833).to_seconds_f64(),
            20_833.0 / 1_000_000_000.0,
            1e-15,
        );
        assert_eq!(SampleDur::<f64>::from_nanos(20_833).to_nanos(), 20_833);

        let dur32 = SampleDur::<f32>::from_seconds_f64(0.5);
        assert_eq!(dur32.get(), 0.5_f32);
        assert_eq!(dur32.to_seconds_f32(), 0.5_f32);
        assert_eq!(dur32.to_seconds_f64(), 0.5_f64);
        let dur64 = SampleDur::<f64>::from_seconds_f32(0.25_f32);
        assert_eq!(dur64.get(), 0.25_f64);
        assert_eq!(dur64.to_seconds_f32(), 0.25_f32);

        let sr32 = SampleRate::new(Frequency::hertz(48_000.0_f32));
        assert_close_f32(sr32.to_sample_dur().get(), 1.0 / 48_000.0, 1e-10);
        assert_eq!(sr32.to_sample_dur().to_sample_rate(), sr32);
    }

    #[cfg(feature = "serde")]
    #[test]
    fn serde_round_trips() {
        let hz = Frequency::hertz(440.0_f64);
        assert_eq!(serde_json::to_string(&hz).unwrap(), "440.0");
        assert_eq!(serde_json::from_str::<Frequency<f64>>("440.0").unwrap(), hz);

        let cps = Frequency::<f64, CyclesPerSample>::cycles_per_sample(0.5);
        assert_eq!(
            serde_json::from_str::<Frequency<f64, CyclesPerSample>>(
                &serde_json::to_string(&cps).unwrap()
            )
            .unwrap(),
            cps
        );

        let rps = Frequency::<f64, RadiansPerSample>::radians_per_sample(1.5);
        assert_eq!(
            serde_json::from_str::<Frequency<f64, RadiansPerSample>>(
                &serde_json::to_string(&rps).unwrap()
            )
            .unwrap(),
            rps
        );

        let midi = MidiNote::new(69.0_f64);
        assert_eq!(
            serde_json::from_str::<MidiNote<f64>>(&serde_json::to_string(&midi).unwrap()).unwrap(),
            midi
        );

        let st = Semitones::new(-12.0_f64);
        assert_eq!(
            serde_json::from_str::<Semitones<f64>>(&serde_json::to_string(&st).unwrap()).unwrap(),
            st
        );

        let midi_u8 = MidiNote::new(69u8);
        assert_eq!(
            serde_json::from_str::<MidiNote<u8>>(&serde_json::to_string(&midi_u8).unwrap())
                .unwrap(),
            midi_u8
        );

        let st_i16 = Semitones::new(-12_i16);
        assert_eq!(
            serde_json::from_str::<Semitones<i16>>(&serde_json::to_string(&st_i16).unwrap())
                .unwrap(),
            st_i16
        );

        let cents = Cents::new(50.0_f32);
        assert_eq!(
            serde_json::from_str::<Cents<f32>>(&serde_json::to_string(&cents).unwrap()).unwrap(),
            cents
        );

        let octave = Octave::new(2.0_f64);
        assert_eq!(
            serde_json::from_str::<Octave<f64>>(&serde_json::to_string(&octave).unwrap()).unwrap(),
            octave
        );

        let ratio = Ratio::new(1.5_f64);
        assert_eq!(
            serde_json::from_str::<Ratio<f64>>(&serde_json::to_string(&ratio).unwrap()).unwrap(),
            ratio
        );

        let sr = SampleRate::new(Frequency::hertz(48_000.0_f64));
        assert_eq!(
            serde_json::from_str::<SampleRate<f64>>(&serde_json::to_string(&sr).unwrap()).unwrap(),
            sr
        );

        let dur = SampleDur::<f32>::new(0.25);
        assert_eq!(
            serde_json::from_str::<SampleDur<f32>>(&serde_json::to_string(&dur).unwrap()).unwrap(),
            dur
        );
    }
}
