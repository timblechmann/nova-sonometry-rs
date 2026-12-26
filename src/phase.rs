//! Phase and phase-increment types generic over scale (`Normalized` `[0, 1)` or `Radians` `[0, 2π)`).

use core::f64::consts::TAU;
use core::marker::PhantomData;
use core::ops::{Add, AddAssign, Div, DivAssign, Mul, MulAssign, Neg, Sub, SubAssign};

use crate::pitch::{
    CyclesPerSample, Frequency, Hertz, RadiansPerSample, Ratio, SampleDur, SampleRate,
};
use crate::scalar::UnitScalar;

const INV_TAU: f64 = 1.0 / TAU;

/// Scaling and wrapping convention for [`Phase`] and [`PhaseIncrement`].
pub trait PhaseScale: Copy + Clone + core::fmt::Debug + Default {
    /// Length of one complete cycle (`1.0` for normalized turns, `2π` for radians).
    const FULL_TURN: f64;

    /// Wraps `value` into `[0, FULL_TURN)` without division.
    fn wrap<T: UnitScalar>(value: T) -> T;
}

/// Normalized phase in turns (`[0, 1)`).
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Normalized;

/// Angular phase in radians (`[0, 2π)`).
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Radians;

impl PhaseScale for Normalized {
    const FULL_TURN: f64 = 1.0;

    #[inline]
    fn wrap<T: UnitScalar>(value: T) -> T {
        value - value.floor()
    }
}

impl PhaseScale for Radians {
    const FULL_TURN: f64 = TAU;

    #[inline]
    fn wrap<T: UnitScalar>(value: T) -> T {
        let turns = value * T::from_f64(INV_TAU);
        value - turns.floor() * T::from_f64(TAU)
    }
}

/// Oscillator/phasor phase generic over scale `S` (defaults to [`Normalized`]).
///
/// `new` stores the value as-is; arithmetic wraps results into `[0, FULL_TURN)`.
#[repr(transparent)]
#[derive(Copy, Clone, Debug, Default, PartialEq, PartialOrd)]
pub struct Phase<T, S = Normalized>(pub T, PhantomData<S>);

/// Per-sample phase step generic over scale `S` (defaults to [`Normalized`]).
#[repr(transparent)]
#[derive(Copy, Clone, Debug, Default, PartialEq, PartialOrd)]
pub struct PhaseIncrement<T, S = Normalized>(pub T, PhantomData<S>);

#[cfg(feature = "serde")]
impl<T: serde::Serialize, S> serde::Serialize for Phase<T, S> {
    fn serialize<Ser: serde::Serializer>(&self, serializer: Ser) -> Result<Ser::Ok, Ser::Error> {
        serde::Serialize::serialize(&self.0, serializer)
    }
}

#[cfg(feature = "serde")]
impl<'de, T: serde::Deserialize<'de>, S> serde::Deserialize<'de> for Phase<T, S> {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        <T as serde::Deserialize<'de>>::deserialize(deserializer)
            .map(|value| Self(value, PhantomData))
    }
}

#[cfg(feature = "serde")]
impl<T: serde::Serialize, S> serde::Serialize for PhaseIncrement<T, S> {
    fn serialize<Ser: serde::Serializer>(&self, serializer: Ser) -> Result<Ser::Ok, Ser::Error> {
        serde::Serialize::serialize(&self.0, serializer)
    }
}

#[cfg(feature = "serde")]
impl<'de, T: serde::Deserialize<'de>, S> serde::Deserialize<'de> for PhaseIncrement<T, S> {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        <T as serde::Deserialize<'de>>::deserialize(deserializer)
            .map(|value| Self(value, PhantomData))
    }
}

impl<T: UnitScalar, S: PhaseScale> Phase<T, S> {
    #[inline]
    pub const fn new(value: T) -> Self {
        Self(value, PhantomData)
    }

    #[inline]
    pub const fn get(self) -> T {
        self.0
    }

    #[inline]
    pub fn zero() -> Self {
        Self(T::from_f64(0.0), PhantomData)
    }
}

impl<T: UnitScalar> Phase<T, Normalized> {
    #[inline]
    pub fn to_radians(self) -> Phase<T, Radians> {
        Phase::new(self.0 * T::from_f64(TAU))
    }
}

impl<T: UnitScalar> Phase<T, Radians> {
    #[inline]
    pub fn to_normalized(self) -> Phase<T, Normalized> {
        Phase::new(self.0 * T::from_f64(INV_TAU))
    }
}

impl<T: UnitScalar, S: PhaseScale> PhaseIncrement<T, S> {
    #[inline]
    pub const fn new(value: T) -> Self {
        Self(value, PhantomData)
    }

    #[inline]
    pub const fn get(self) -> T {
        self.0
    }

    #[inline]
    pub fn zero() -> Self {
        Self(T::from_f64(0.0), PhantomData)
    }

    /// Fast-path constructor using a precomputed sample duration (no division).
    #[inline]
    pub fn from_frequency_sample_dur(freq: Frequency<T, Hertz>, sample_dur: SampleDur<T>) -> Self {
        Self(
            freq.get() * sample_dur.0 * T::from_f64(S::FULL_TURN),
            PhantomData,
        )
    }

    /// Setup-path constructor computing `1.0 / sample_rate`.
    #[inline]
    pub fn from_frequency(freq: Frequency<T, Hertz>, sample_rate: SampleRate<T>) -> Self {
        Self(
            freq.get() * (T::from_f64(1.0) / sample_rate.0.0) * T::from_f64(S::FULL_TURN),
            PhantomData,
        )
    }
}

impl<T: UnitScalar> PhaseIncrement<T, Normalized> {
    #[inline]
    pub const fn from_cycles_per_sample(freq: Frequency<T, CyclesPerSample>) -> Self {
        Self::new(freq.get())
    }

    #[inline]
    pub fn from_radians_per_sample(omega: Frequency<T, RadiansPerSample>) -> Self {
        Self::new(omega.get() * T::from_f64(INV_TAU))
    }

    #[inline]
    pub fn to_radians(self) -> PhaseIncrement<T, Radians> {
        PhaseIncrement::new(self.0 * T::from_f64(TAU))
    }
}

impl<T: UnitScalar> PhaseIncrement<T, Radians> {
    #[inline]
    pub fn from_cycles_per_sample(freq: Frequency<T, CyclesPerSample>) -> Self {
        Self::new(freq.get() * T::from_f64(TAU))
    }

    #[inline]
    pub const fn from_radians_per_sample(omega: Frequency<T, RadiansPerSample>) -> Self {
        Self::new(omega.get())
    }

    #[inline]
    pub fn to_normalized(self) -> PhaseIncrement<T, Normalized> {
        PhaseIncrement::new(self.0 * T::from_f64(INV_TAU))
    }
}

impl<T: UnitScalar> From<Phase<T, Normalized>> for Phase<T, Radians> {
    #[inline]
    fn from(value: Phase<T, Normalized>) -> Self {
        value.to_radians()
    }
}

impl<T: UnitScalar> From<Phase<T, Radians>> for Phase<T, Normalized> {
    #[inline]
    fn from(value: Phase<T, Radians>) -> Self {
        value.to_normalized()
    }
}

impl<T: UnitScalar> From<PhaseIncrement<T, Normalized>> for PhaseIncrement<T, Radians> {
    #[inline]
    fn from(value: PhaseIncrement<T, Normalized>) -> Self {
        value.to_radians()
    }
}

impl<T: UnitScalar> From<PhaseIncrement<T, Radians>> for PhaseIncrement<T, Normalized> {
    #[inline]
    fn from(value: PhaseIncrement<T, Radians>) -> Self {
        value.to_normalized()
    }
}

impl<T: UnitScalar> From<Frequency<T, CyclesPerSample>> for PhaseIncrement<T, Normalized> {
    #[inline]
    fn from(value: Frequency<T, CyclesPerSample>) -> Self {
        Self::from_cycles_per_sample(value)
    }
}

impl<T: UnitScalar> From<Frequency<T, CyclesPerSample>> for PhaseIncrement<T, Radians> {
    #[inline]
    fn from(value: Frequency<T, CyclesPerSample>) -> Self {
        Self::from_cycles_per_sample(value)
    }
}

impl<T: UnitScalar> From<Frequency<T, RadiansPerSample>> for PhaseIncrement<T, Radians> {
    #[inline]
    fn from(value: Frequency<T, RadiansPerSample>) -> Self {
        Self::from_radians_per_sample(value)
    }
}

impl<T: UnitScalar> From<Frequency<T, RadiansPerSample>> for PhaseIncrement<T, Normalized> {
    #[inline]
    fn from(value: Frequency<T, RadiansPerSample>) -> Self {
        Self::from_radians_per_sample(value)
    }
}

impl<T: UnitScalar, S: PhaseScale> Add<PhaseIncrement<T, S>> for Phase<T, S> {
    type Output = Self;

    #[inline]
    fn add(self, rhs: PhaseIncrement<T, S>) -> Self::Output {
        Self(S::wrap(self.0 + rhs.0), PhantomData)
    }
}

impl<T: UnitScalar, S: PhaseScale> AddAssign<PhaseIncrement<T, S>> for Phase<T, S> {
    #[inline]
    fn add_assign(&mut self, rhs: PhaseIncrement<T, S>) {
        self.0 = S::wrap(self.0 + rhs.0);
    }
}

impl<T: UnitScalar, S: PhaseScale> Sub<PhaseIncrement<T, S>> for Phase<T, S> {
    type Output = Self;

    #[inline]
    fn sub(self, rhs: PhaseIncrement<T, S>) -> Self::Output {
        Self(S::wrap(self.0 - rhs.0), PhantomData)
    }
}

impl<T: UnitScalar, S: PhaseScale> SubAssign<PhaseIncrement<T, S>> for Phase<T, S> {
    #[inline]
    fn sub_assign(&mut self, rhs: PhaseIncrement<T, S>) {
        self.0 = S::wrap(self.0 - rhs.0);
    }
}

impl<T: UnitScalar, S: PhaseScale> Sub for Phase<T, S> {
    type Output = PhaseIncrement<T, S>;

    #[inline]
    fn sub(self, rhs: Self) -> Self::Output {
        PhaseIncrement(S::wrap(self.0 - rhs.0), PhantomData)
    }
}

impl<T: UnitScalar, S: PhaseScale> Add for PhaseIncrement<T, S> {
    type Output = Self;

    #[inline]
    fn add(self, rhs: Self) -> Self::Output {
        Self(self.0 + rhs.0, PhantomData)
    }
}

impl<T: UnitScalar, S: PhaseScale> AddAssign for PhaseIncrement<T, S> {
    #[inline]
    fn add_assign(&mut self, rhs: Self) {
        self.0 = self.0 + rhs.0;
    }
}

impl<T: UnitScalar, S: PhaseScale> Sub for PhaseIncrement<T, S> {
    type Output = Self;

    #[inline]
    fn sub(self, rhs: Self) -> Self::Output {
        Self(self.0 - rhs.0, PhantomData)
    }
}

impl<T: UnitScalar, S: PhaseScale> SubAssign for PhaseIncrement<T, S> {
    #[inline]
    fn sub_assign(&mut self, rhs: Self) {
        self.0 = self.0 - rhs.0;
    }
}

impl<T: UnitScalar, S: PhaseScale> Neg for PhaseIncrement<T, S> {
    type Output = Self;

    #[inline]
    fn neg(self) -> Self::Output {
        Self(-self.0, PhantomData)
    }
}

impl<T: UnitScalar, S: PhaseScale> Mul<T> for PhaseIncrement<T, S> {
    type Output = Self;

    #[inline]
    fn mul(self, rhs: T) -> Self::Output {
        Self(self.0 * rhs, PhantomData)
    }
}

impl<T: UnitScalar, S: PhaseScale> MulAssign<T> for PhaseIncrement<T, S> {
    #[inline]
    fn mul_assign(&mut self, rhs: T) {
        self.0 = self.0 * rhs;
    }
}

impl<T: UnitScalar, S: PhaseScale> Mul<Ratio<T>> for PhaseIncrement<T, S> {
    type Output = Self;

    #[inline]
    fn mul(self, rhs: Ratio<T>) -> Self::Output {
        Self(self.0 * rhs.get(), PhantomData)
    }
}

impl<T: UnitScalar, S: PhaseScale> MulAssign<Ratio<T>> for PhaseIncrement<T, S> {
    #[inline]
    fn mul_assign(&mut self, rhs: Ratio<T>) {
        self.0 = self.0 * rhs.get();
    }
}

impl<T: UnitScalar, S: PhaseScale> Div<T> for PhaseIncrement<T, S> {
    type Output = Self;

    #[inline]
    fn div(self, rhs: T) -> Self::Output {
        Self(self.0 / rhs, PhantomData)
    }
}

impl<T: UnitScalar, S: PhaseScale> DivAssign<T> for PhaseIncrement<T, S> {
    #[inline]
    fn div_assign(&mut self, rhs: T) {
        self.0 = self.0 / rhs;
    }
}

/// ```compile_fail
/// use nova_sonometry::Phase;
/// let p = Phase::<f64>::zero();
/// let _ = p * 2.0;
/// ```
///
/// ```compile_fail
/// use nova_sonometry::Phase;
/// let p = Phase::<f64>::zero();
/// let _ = p + p;
/// ```
#[cfg(doctest)]
mod compile_fail_examples {}

#[cfg(test)]
mod tests {
    use core::f64::consts::{PI, TAU};

    use super::{Normalized, Phase, PhaseIncrement, Radians};
    use crate::pitch::{Frequency, Ratio, SampleDur, SampleRate};

    #[cfg(feature = "wide")]
    fn assert_close_f32(a: f32, b: f32, eps: f32) {
        assert!((a - b).abs() <= eps, "expected {b}, got {a} (eps {eps})");
    }

    fn assert_close_f64(a: f64, b: f64, eps: f64) {
        assert!((a - b).abs() <= eps, "expected {b}, got {a} (eps {eps})");
    }

    #[test]
    fn wrap_normalized_and_radians() {
        let zero = PhaseIncrement::<f64>::zero();
        assert_close_f64((Phase::<f64>::new(1.25) + zero).get(), 0.25, 1e-12);
        assert_close_f64((Phase::<f64>::new(-0.25) + zero).get(), 0.75, 1e-12);
        assert_close_f64((Phase::<f64>::new(3.0) + zero).get(), 0.0, 1e-12);

        let zero_rad = PhaseIncrement::<f64, Radians>::zero();
        assert_close_f64(
            (Phase::<f64, Radians>::new(TAU + PI) + zero_rad).get(),
            PI,
            1e-12,
        );
        assert_close_f64(
            (Phase::<f64, Radians>::new(-PI * 0.5) + zero_rad).get(),
            TAU - PI * 0.5,
            1e-12,
        );
    }

    #[test]
    fn wrapping_add_and_fast_increment() {
        let inc: PhaseIncrement<f64> = PhaseIncrement::from_frequency_sample_dur(
            Frequency::new(12_000.0),
            SampleDur::<f64>::new(1.0 / 48_000.0),
        );
        assert_close_f64(inc.get(), 0.25, 1e-12);

        let mut p = Phase::zero();
        for expected in [0.25, 0.5, 0.75, 0.0, 0.25] {
            p += inc;
            assert_close_f64(p.get(), expected, 1e-12);
        }

        let pu: Phase<f64> = Phase::new(0.8);
        assert_close_f64((pu + inc).get(), 0.05, 1e-12);
        assert_close_f64((pu - inc).get(), 0.55, 1e-12);
        let mut p_sub: Phase<f64> = Phase::new(0.1);
        p_sub -= inc;
        assert_close_f64(p_sub.get(), 0.85, 1e-12);

        let inc_rad: PhaseIncrement<f64, Radians> = PhaseIncrement::from_frequency(
            Frequency::hertz(12_000.0),
            SampleRate::new(Frequency::hertz(48_000.0)),
        );
        assert_close_f64(inc_rad.get(), PI * 0.5, 1e-12);
        assert_close_f64(inc_rad.to_normalized().get(), 0.25, 1e-12);
        assert_close_f64(inc.to_radians().get(), PI * 0.5, 1e-12);
    }

    #[test]
    fn frequency_and_ops() {
        let n = Frequency::cycles_per_sample(0.25_f64);
        let inc_n: PhaseIncrement<f64, Normalized> = n.into();
        let inc_r: PhaseIncrement<f64, Radians> = n.into();
        assert_close_f64(inc_n.get(), 0.25, 1e-12);
        assert_close_f64(inc_r.get(), PI * 0.5, 1e-12);

        let omega = Frequency::radians_per_sample(PI * 0.5);
        assert_close_f64(
            PhaseIncrement::<f64, Normalized>::from(omega).get(),
            0.25,
            1e-12,
        );
        assert_close_f64(
            PhaseIncrement::<f64, Radians>::from(omega).get(),
            PI * 0.5,
            1e-12,
        );

        let doubled = inc_n * Ratio::new(2.0);
        assert_close_f64(doubled.get(), 0.5, 1e-12);
        assert_close_f64((-inc_n).get(), -0.25, 1e-12);

        let a: Phase<f64> = Phase::new(0.7);
        let b: Phase<f64> = Phase::new(0.2);
        assert_close_f64((a - b).get(), 0.5, 1e-12);
        assert_close_f64(
            (Phase::<f64>::new(0.1) - Phase::<f64>::new(0.9)).get(),
            0.2,
            1e-12,
        );
        assert_close_f64(
            (Phase::<f64>::new(0.4) - Phase::<f64>::new(0.7)).get(),
            0.7,
            1e-12,
        );
        assert_close_f64((b + inc_n).get(), 0.45, 1e-12);
        assert_close_f64((a - inc_n).get(), 0.45, 1e-12);

        let p_rad = a.to_radians();
        assert_close_f64(p_rad.to_normalized().get(), 0.7, 1e-12);
    }

    #[cfg(feature = "wide")]
    #[test]
    fn wide_phase() {
        use wide::f32x4;

        let mut p = Phase::<f32x4>::new(f32x4::from([0.9, -0.1, 0.25, 1.5]));
        let inc = PhaseIncrement::new(f32x4::splat(0.25));
        p += inc;
        let arr = p.get().to_array();
        assert_close_f32(arr[0], 0.15, 1e-5);
        assert_close_f32(arr[1], 0.15, 1e-5);
        assert_close_f32(arr[2], 0.5, 1e-5);
        assert_close_f32(arr[3], 0.75, 1e-5);
    }

    #[cfg(feature = "portable-simd")]
    #[test]
    fn portable_simd_phase() {
        use core::simd::f64x2;

        let mut p = Phase::<f64x2, Radians>::new(f64x2::from_array([TAU - 0.1, -0.5]));
        p += PhaseIncrement::new(f64x2::splat(0.2));
        let arr = p.get().to_array();
        assert_close_f64(arr[0], 0.1, 1e-12);
        assert_close_f64(arr[1], TAU - 0.3, 1e-12);
    }

    #[cfg(feature = "serde")]
    #[test]
    fn serde_round_trips() {
        let phase = Phase::<f64>::new(0.25);
        assert_eq!(serde_json::to_string(&phase).unwrap(), "0.25");
        assert_eq!(
            serde_json::from_str::<Phase<f64>>("0.25").unwrap(),
            Phase::<f64, Normalized>::new(0.25)
        );

        let phase_rad = Phase::<f64, Radians>::new(1.5);
        assert_eq!(
            serde_json::from_str::<Phase<f64, Radians>>(
                &serde_json::to_string(&phase_rad).unwrap()
            )
            .unwrap(),
            phase_rad
        );

        let inc = PhaseIncrement::<f64, Radians>::new(0.5);
        assert_eq!(
            serde_json::from_str::<PhaseIncrement<f64, Radians>>(
                &serde_json::to_string(&inc).unwrap()
            )
            .unwrap(),
            inc
        );

        assert!(serde_json::from_str::<Phase<f64>>("\"turn\"").is_err());
    }
}
