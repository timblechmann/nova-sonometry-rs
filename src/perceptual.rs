//! Perceptual frequency scales (`Mel`, `Bark`, `Erb`).

use core::marker::PhantomData;

use crate::pitch::Frequency;
use crate::scalar::UnitScalar;

const HTK_SCALE: f64 = 2595.0;
const HTK_INV_SCALE: f64 = 1.0 / 2595.0;
const HTK_BREAK_HZ: f64 = 700.0;

const SLANEY_F_SP: f64 = 200.0 / 3.0;
const SLANEY_INV_F_SP: f64 = 3.0 / 200.0;
const SLANEY_MIN_LOG_HZ: f64 = 1000.0;
const SLANEY_INV_MIN_LOG_HZ: f64 = 1.0 / 1000.0;
const SLANEY_MIN_LOG_MEL: f64 = 15.0;
// log2(6.4) / 27.0 and its reciprocal for log2/exp2 Slaney conversion.
const SLANEY_LOG2_STEP: f64 = 0.099_187_848_337_505_1;
const SLANEY_INV_LOG2_STEP: f64 = 1.0 / SLANEY_LOG2_STEP;

const BARK_A: f64 = 26.81;
const BARK_B: f64 = 1960.0;
const BARK_OFFSET: f64 = 0.53;
const BARK_INV_TOP: f64 = BARK_A - BARK_OFFSET;

const ERB_SCALE: f64 = 21.4;
const ERB_INV_SCALE: f64 = 1.0 / 21.4;
const ERB_COEFF: f64 = 0.00437;
const ERB_INV_COEFF: f64 = 1.0 / 0.00437;

/// Conversion convention for [`Mel`].
pub trait MelScale: Copy + Clone + core::fmt::Debug + Default {
    fn hz_to_mel<T: UnitScalar>(hz: T) -> T;
    fn mel_to_hz<T: UnitScalar>(mel: T) -> T;
}

/// HTK Mel scale (`2595 * log10(1 + f / 700)`).
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Htk;

/// Slaney (Auditory Toolbox / librosa) Mel scale: linear below 1 kHz, logarithmic above.
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Slaney;

impl MelScale for Htk {
    #[inline]
    fn hz_to_mel<T: UnitScalar>(hz: T) -> T {
        let arg = T::from_f64(1.0) + hz * T::from_f64(1.0 / HTK_BREAK_HZ);
        (T::from_f64(HTK_SCALE) * arg.log10()).max(T::min_finite())
    }

    #[inline]
    fn mel_to_hz<T: UnitScalar>(mel: T) -> T {
        T::from_f64(HTK_BREAK_HZ) * ((mel * T::from_f64(HTK_INV_SCALE)).exp10() - T::from_f64(1.0))
    }
}

impl MelScale for Slaney {
    #[inline]
    fn hz_to_mel<T: UnitScalar>(hz: T) -> T {
        let linear = hz * T::from_f64(SLANEY_INV_F_SP);
        let log_mel = T::from_f64(SLANEY_MIN_LOG_MEL)
            + ((hz * T::from_f64(SLANEY_INV_MIN_LOG_HZ)).log2()
                * T::from_f64(SLANEY_INV_LOG2_STEP))
            .max(T::min_finite());
        hz.select_lt(T::from_f64(SLANEY_MIN_LOG_HZ), linear, log_mel)
    }

    #[inline]
    fn mel_to_hz<T: UnitScalar>(mel: T) -> T {
        let linear = mel * T::from_f64(SLANEY_F_SP);
        let log_hz = T::from_f64(SLANEY_MIN_LOG_HZ)
            * ((mel - T::from_f64(SLANEY_MIN_LOG_MEL)) * T::from_f64(SLANEY_LOG2_STEP)).exp2();
        mel.select_lt(T::from_f64(SLANEY_MIN_LOG_MEL), linear, log_hz)
    }
}

/// Frequency on the Mel scale, generic over scale convention `S` (defaults to [`Htk`]).
#[repr(transparent)]
#[derive(Copy, Clone, Debug, Default, PartialEq, PartialOrd)]
pub struct Mel<T, S = Htk>(pub T, PhantomData<S>);

/// Critical-band rate on the Bark scale (Traunmüller formula).
#[repr(transparent)]
#[derive(Copy, Clone, Debug, Default, PartialEq, PartialOrd)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(transparent))]
pub struct Bark<T>(pub T);

/// Equivalent Rectangular Bandwidth (ERB) rate (Glasberg & Moore formula).
#[repr(transparent)]
#[derive(Copy, Clone, Debug, Default, PartialEq, PartialOrd)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(transparent))]
pub struct Erb<T>(pub T);

#[cfg(feature = "serde")]
impl<T: serde::Serialize, S> serde::Serialize for Mel<T, S> {
    fn serialize<Ser: serde::Serializer>(&self, serializer: Ser) -> Result<Ser::Ok, Ser::Error> {
        serde::Serialize::serialize(&self.0, serializer)
    }
}

#[cfg(feature = "serde")]
impl<'de, T: serde::Deserialize<'de>, S> serde::Deserialize<'de> for Mel<T, S> {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        <T as serde::Deserialize<'de>>::deserialize(deserializer)
            .map(|value| Self(value, PhantomData))
    }
}

impl<T: UnitScalar, S: MelScale> Mel<T, S> {
    #[inline]
    pub const fn new(value: T) -> Self {
        Self(value, PhantomData)
    }

    #[inline]
    pub const fn get(self) -> T {
        self.0
    }

    #[inline]
    pub fn from_frequency(hz: Frequency<T>) -> Self {
        Self(S::hz_to_mel(hz.get()), PhantomData)
    }

    #[inline]
    pub fn to_frequency(self) -> Frequency<T> {
        Frequency::new(S::mel_to_hz(self.0))
    }
}

impl<T: UnitScalar> Bark<T> {
    #[inline]
    pub const fn new(value: T) -> Self {
        Self(value)
    }

    #[inline]
    pub const fn get(self) -> T {
        self.0
    }

    #[inline]
    pub fn from_frequency(hz: Frequency<T>) -> Self {
        let f = hz.get();
        Self((T::from_f64(BARK_A) * f / (T::from_f64(BARK_B) + f)) - T::from_f64(BARK_OFFSET))
    }

    #[inline]
    pub fn to_frequency(self) -> Frequency<T> {
        Frequency::new(
            T::from_f64(BARK_B) * (self.0 + T::from_f64(BARK_OFFSET))
                / (T::from_f64(BARK_INV_TOP) - self.0),
        )
    }
}

impl<T: UnitScalar> Erb<T> {
    #[inline]
    pub const fn new(value: T) -> Self {
        Self(value)
    }

    #[inline]
    pub const fn get(self) -> T {
        self.0
    }

    /// Converts from Hz, clamping non-positive log arguments to `T::min_finite()`.
    #[inline]
    pub fn from_frequency(hz: Frequency<T>) -> Self {
        let arg = T::from_f64(1.0) + T::from_f64(ERB_COEFF) * hz.get();
        Self((T::from_f64(ERB_SCALE) * arg.log10()).max(T::min_finite()))
    }

    #[inline]
    pub fn to_frequency(self) -> Frequency<T> {
        Frequency::new(
            ((self.0 * T::from_f64(ERB_INV_SCALE)).exp10() - T::from_f64(1.0))
                * T::from_f64(ERB_INV_COEFF),
        )
    }
}

impl<T: UnitScalar, S: MelScale> From<Frequency<T>> for Mel<T, S> {
    #[inline]
    fn from(value: Frequency<T>) -> Self {
        Self::from_frequency(value)
    }
}

impl<T: UnitScalar, S: MelScale> From<Mel<T, S>> for Frequency<T> {
    #[inline]
    fn from(value: Mel<T, S>) -> Self {
        value.to_frequency()
    }
}

impl<T: UnitScalar> From<Frequency<T>> for Bark<T> {
    #[inline]
    fn from(value: Frequency<T>) -> Self {
        Self::from_frequency(value)
    }
}

impl<T: UnitScalar> From<Bark<T>> for Frequency<T> {
    #[inline]
    fn from(value: Bark<T>) -> Self {
        value.to_frequency()
    }
}

impl<T: UnitScalar> From<Frequency<T>> for Erb<T> {
    #[inline]
    fn from(value: Frequency<T>) -> Self {
        Self::from_frequency(value)
    }
}

impl<T: UnitScalar> From<Erb<T>> for Frequency<T> {
    #[inline]
    fn from(value: Erb<T>) -> Self {
        value.to_frequency()
    }
}

#[cfg(test)]
mod tests {
    use super::{Bark, Erb, Htk, Mel, Slaney};
    use crate::pitch::Frequency;

    #[cfg(feature = "wide")]
    fn assert_close_f32(a: f32, b: f32, eps: f32) {
        assert!((a - b).abs() <= eps, "expected {b}, got {a} (eps {eps})");
    }

    fn assert_close_f64(a: f64, b: f64, eps: f64) {
        assert!((a - b).abs() <= eps, "expected {b}, got {a} (eps {eps})");
    }

    #[test]
    fn mel_htk_references_and_round_trip() {
        let m0: Mel<f64> = Mel::from_frequency(Frequency::new(0.0));
        assert_close_f64(m0.get(), 0.0, 1e-12);
        let m700: Mel<f64, Htk> = Mel::from(Frequency::new(700.0));
        assert_close_f64(m700.get(), 2595.0 * 2.0_f64.log10(), 1e-9);

        for &hz in &[0.0_f64, 100.0, 440.0, 1000.0, 4000.0, 16_000.0] {
            let mel: Mel<f64> = Mel::from_frequency(Frequency::new(hz));
            assert_close_f64(mel.to_frequency().get(), hz, hz.max(1.0) * 1e-11);
        }

        let clamped: Mel<f32> = Mel::from_frequency(Frequency::new(-700.0));
        assert_eq!(clamped.get(), f32::MIN);
    }

    #[test]
    fn mel_slaney_references_and_round_trip() {
        let m0: Mel<f64, Slaney> = Mel::from_frequency(Frequency::new(0.0));
        assert_close_f64(m0.get(), 0.0, 1e-12);
        let m500: Mel<f64, Slaney> = Mel::from_frequency(Frequency::new(500.0));
        assert_close_f64(m500.get(), 7.5, 1e-12);
        let m1000: Mel<f64, Slaney> = Mel::from_frequency(Frequency::new(1000.0));
        assert_close_f64(m1000.get(), 15.0, 1e-12);
        let m6400: Mel<f64, Slaney> = Mel::from_frequency(Frequency::new(6400.0));
        assert_close_f64(m6400.get(), 42.0, 1e-10);

        for &hz in &[
            0.0_f64, 200.0, 500.0, 999.9, 1000.0, 2000.0, 6400.0, 16_000.0,
        ] {
            let mel: Mel<f64, Slaney> = Mel::from_frequency(Frequency::new(hz));
            assert_close_f64(mel.to_frequency().get(), hz, hz.max(1.0) * 1e-10);
        }
    }

    #[test]
    fn bark_references_and_round_trip() {
        assert_close_f64(
            Bark::from_frequency(Frequency::new(0.0_f64)).get(),
            -0.53,
            1e-12,
        );
        assert_close_f64(
            Bark::from_frequency(Frequency::new(1960.0_f64)).get(),
            13.405 - 0.53,
            1e-12,
        );

        for &hz in &[0.0_f64, 100.0, 440.0, 1000.0, 4000.0, 15_000.0] {
            let bark = Bark::from(Frequency::new(hz));
            assert_close_f64(Frequency::from(bark).get(), hz, hz.max(1.0) * 1e-11);
        }
    }

    #[test]
    fn erb_references_and_round_trip() {
        assert_close_f64(
            Erb::from_frequency(Frequency::new(0.0_f64)).get(),
            0.0,
            1e-12,
        );
        for &hz in &[0.0_f64, 100.0, 440.0, 1000.0, 4000.0, 16_000.0] {
            let erb = Erb::from(Frequency::new(hz));
            assert_close_f64(Frequency::from(erb).get(), hz, hz.max(1.0) * 1e-11);
        }

        assert_eq!(
            Erb::from_frequency(Frequency::new(-1000.0_f32)).get(),
            f32::MIN
        );
    }

    #[cfg(feature = "wide")]
    #[test]
    fn wide_perceptual() {
        use wide::f32x4;

        let hz = Frequency::new(f32x4::from([0.0, 500.0, 1000.0, 6400.0]));
        let slaney: Mel<f32x4, Slaney> = Mel::from_frequency(hz);
        let arr = slaney.get().to_array();
        assert_close_f32(arr[0], 0.0, 1e-5);
        assert_close_f32(arr[1], 7.5, 1e-5);
        assert_close_f32(arr[2], 15.0, 1e-4);
        assert_close_f32(arr[3], 42.0, 1e-3);

        let back = slaney.to_frequency().get().to_array();
        assert_close_f32(back[1], 500.0, 1e-3);
        assert_close_f32(back[3], 6400.0, 1e-1);
    }

    #[cfg(feature = "portable-simd")]
    #[test]
    fn portable_simd_perceptual() {
        use core::simd::f64x2;

        let hz = Frequency::new(f64x2::from_array([0.0, 6400.0]));
        let slaney: Mel<f64x2, Slaney> = Mel::from_frequency(hz);
        let arr = slaney.get().to_array();
        assert_close_f64(arr[0], 0.0, 1e-12);
        assert_close_f64(arr[1], 42.0, 1e-10);
    }

    #[cfg(feature = "serde")]
    #[test]
    fn serde_round_trips() {
        let htk = Mel::<f64>::new(100.0);
        assert_eq!(serde_json::to_string(&htk).unwrap(), "100.0");
        assert_eq!(
            serde_json::from_str::<Mel<f64>>("100.0").unwrap(),
            Mel::<f64, Htk>::new(100.0)
        );

        let slaney = Mel::<f64, Slaney>::new(42.0);
        assert_eq!(
            serde_json::from_str::<Mel<f64, Slaney>>(&serde_json::to_string(&slaney).unwrap())
                .unwrap(),
            slaney
        );

        let bark = Bark::new(13.5_f64);
        assert_eq!(
            serde_json::from_str::<Bark<f64>>(&serde_json::to_string(&bark).unwrap()).unwrap(),
            bark
        );

        let erb = Erb::new(21.0_f32);
        assert_eq!(
            serde_json::from_str::<Erb<f32>>(&serde_json::to_string(&erb).unwrap()).unwrap(),
            erb
        );
    }
}
