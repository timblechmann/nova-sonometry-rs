//! Linear amplitude and decibel (amplitude ratio) units.
//!
//! `Amplitude` and `Power` are dimensionless gains, closed under multiplication and division.

use core::ops::{Add, AddAssign, Div, DivAssign, Mul, MulAssign, Neg, Sub, SubAssign};

use crate::scalar::UnitScalar;

const DB_SCALE: f64 = 20.0;
const INV_DB_SCALE: f64 = 1.0 / 20.0;
const POWER_DB_SCALE: f64 = 10.0;
const INV_POWER_DB_SCALE: f64 = 1.0 / 10.0;

/// Linear amplitude gain.
#[repr(transparent)]
#[derive(Copy, Clone, Debug, Default, PartialEq, PartialOrd)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(transparent))]
pub struct Amplitude<T>(pub T);

/// Linear power / energy ratio.
#[repr(transparent)]
#[derive(Copy, Clone, Debug, Default, PartialEq, PartialOrd)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(transparent))]
pub struct Power<T>(pub T);

/// Decibel level (`20 * log10(amp)` for amplitude, `10 * log10(power)` for power).
#[repr(transparent)]
#[derive(Copy, Clone, Debug, Default, PartialEq, PartialOrd)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(transparent))]
pub struct Decibel<T>(pub T);

impl<T: UnitScalar> Amplitude<T> {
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

    #[inline]
    pub fn zero() -> Self {
        Self(T::from_f64(0.0))
    }

    /// Converts to decibels, clamping non-positive inputs to `T::min_finite()`.
    #[inline]
    pub fn to_decibel(self) -> Decibel<T> {
        Decibel((T::from_f64(DB_SCALE) * self.0.log10()).max(T::min_finite()))
    }

    #[inline]
    pub fn from_decibel(db: Decibel<T>) -> Self {
        db.to_amplitude()
    }

    #[inline]
    pub fn to_power(self) -> Power<T> {
        Power(self.0 * self.0)
    }

    #[inline]
    pub fn from_power(power: Power<T>) -> Self {
        power.to_amplitude()
    }
}

impl<T: UnitScalar> Power<T> {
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

    #[inline]
    pub fn zero() -> Self {
        Self(T::from_f64(0.0))
    }

    /// Converts to decibels (`10 * log10(power)`), clamping non-positive inputs to `T::min_finite()`.
    #[inline]
    pub fn to_decibel(self) -> Decibel<T> {
        Decibel((T::from_f64(POWER_DB_SCALE) * self.0.log10()).max(T::min_finite()))
    }

    #[inline]
    pub fn from_decibel(db: Decibel<T>) -> Self {
        db.to_power()
    }

    #[inline]
    pub fn to_amplitude(self) -> Amplitude<T> {
        Amplitude(self.0.sqrt())
    }

    #[inline]
    pub fn from_amplitude(amplitude: Amplitude<T>) -> Self {
        amplitude.to_power()
    }
}

impl<T: UnitScalar> Decibel<T> {
    #[inline]
    pub const fn new(value: T) -> Self {
        Self(value)
    }

    #[inline]
    pub const fn get(self) -> T {
        self.0
    }

    #[inline]
    pub fn zero() -> Self {
        Self(T::from_f64(0.0))
    }

    #[inline]
    pub fn to_amplitude(self) -> Amplitude<T> {
        Amplitude((self.0 * T::from_f64(INV_DB_SCALE)).exp10())
    }

    #[inline]
    pub fn from_amplitude(amplitude: Amplitude<T>) -> Self {
        amplitude.to_decibel()
    }

    #[inline]
    pub fn to_power(self) -> Power<T> {
        Power((self.0 * T::from_f64(INV_POWER_DB_SCALE)).exp10())
    }

    #[inline]
    pub fn from_power(power: Power<T>) -> Self {
        power.to_decibel()
    }
}

impl<T: UnitScalar> From<Amplitude<T>> for Decibel<T> {
    #[inline]
    fn from(value: Amplitude<T>) -> Self {
        value.to_decibel()
    }
}

impl<T: UnitScalar> From<Decibel<T>> for Amplitude<T> {
    #[inline]
    fn from(value: Decibel<T>) -> Self {
        value.to_amplitude()
    }
}

impl<T: UnitScalar> From<Power<T>> for Decibel<T> {
    #[inline]
    fn from(value: Power<T>) -> Self {
        value.to_decibel()
    }
}

impl<T: UnitScalar> From<Decibel<T>> for Power<T> {
    #[inline]
    fn from(value: Decibel<T>) -> Self {
        value.to_power()
    }
}

impl<T: UnitScalar> From<Amplitude<T>> for Power<T> {
    #[inline]
    fn from(value: Amplitude<T>) -> Self {
        value.to_power()
    }
}

impl<T: UnitScalar> From<Power<T>> for Amplitude<T> {
    #[inline]
    fn from(value: Power<T>) -> Self {
        value.to_amplitude()
    }
}

impl<T: UnitScalar> Mul<T> for Power<T> {
    type Output = Self;

    #[inline]
    fn mul(self, rhs: T) -> Self::Output {
        Self(self.0 * rhs)
    }
}

impl<T: UnitScalar> MulAssign<T> for Power<T> {
    #[inline]
    fn mul_assign(&mut self, rhs: T) {
        self.0 = self.0 * rhs;
    }
}

impl<T: UnitScalar> Div<T> for Power<T> {
    type Output = Self;

    #[inline]
    fn div(self, rhs: T) -> Self::Output {
        Self(self.0 / rhs)
    }
}

impl<T: UnitScalar> DivAssign<T> for Power<T> {
    #[inline]
    fn div_assign(&mut self, rhs: T) {
        self.0 = self.0 / rhs;
    }
}

impl<T: UnitScalar> Mul for Power<T> {
    type Output = Self;

    #[inline]
    fn mul(self, rhs: Self) -> Self::Output {
        Self(self.0 * rhs.0)
    }
}

impl<T: UnitScalar> MulAssign for Power<T> {
    #[inline]
    fn mul_assign(&mut self, rhs: Self) {
        self.0 = self.0 * rhs.0;
    }
}

impl<T: UnitScalar> Div for Power<T> {
    type Output = Self;

    #[inline]
    fn div(self, rhs: Self) -> Self::Output {
        Self(self.0 / rhs.0)
    }
}

impl<T: UnitScalar> DivAssign for Power<T> {
    #[inline]
    fn div_assign(&mut self, rhs: Self) {
        self.0 = self.0 / rhs.0;
    }
}

impl<T: UnitScalar> Mul<T> for Amplitude<T> {
    type Output = Self;

    #[inline]
    fn mul(self, rhs: T) -> Self::Output {
        Self(self.0 * rhs)
    }
}

impl<T: UnitScalar> MulAssign<T> for Amplitude<T> {
    #[inline]
    fn mul_assign(&mut self, rhs: T) {
        self.0 = self.0 * rhs;
    }
}

impl<T: UnitScalar> Div<T> for Amplitude<T> {
    type Output = Self;

    #[inline]
    fn div(self, rhs: T) -> Self::Output {
        Self(self.0 / rhs)
    }
}

impl<T: UnitScalar> DivAssign<T> for Amplitude<T> {
    #[inline]
    fn div_assign(&mut self, rhs: T) {
        self.0 = self.0 / rhs;
    }
}

impl<T: UnitScalar> Mul for Amplitude<T> {
    type Output = Self;

    #[inline]
    fn mul(self, rhs: Self) -> Self::Output {
        Self(self.0 * rhs.0)
    }
}

impl<T: UnitScalar> MulAssign for Amplitude<T> {
    #[inline]
    fn mul_assign(&mut self, rhs: Self) {
        self.0 = self.0 * rhs.0;
    }
}

impl<T: UnitScalar> Div for Amplitude<T> {
    type Output = Self;

    #[inline]
    fn div(self, rhs: Self) -> Self::Output {
        Self(self.0 / rhs.0)
    }
}

impl<T: UnitScalar> DivAssign for Amplitude<T> {
    #[inline]
    fn div_assign(&mut self, rhs: Self) {
        self.0 = self.0 / rhs.0;
    }
}

impl<T: UnitScalar> Add for Decibel<T> {
    type Output = Self;

    #[inline]
    fn add(self, rhs: Self) -> Self::Output {
        Self(self.0 + rhs.0)
    }
}

impl<T: UnitScalar> AddAssign for Decibel<T> {
    #[inline]
    fn add_assign(&mut self, rhs: Self) {
        self.0 = self.0 + rhs.0;
    }
}

impl<T: UnitScalar> Sub for Decibel<T> {
    type Output = Self;

    #[inline]
    fn sub(self, rhs: Self) -> Self::Output {
        Self(self.0 - rhs.0)
    }
}

impl<T: UnitScalar> SubAssign for Decibel<T> {
    #[inline]
    fn sub_assign(&mut self, rhs: Self) {
        self.0 = self.0 - rhs.0;
    }
}

impl<T: UnitScalar> Neg for Decibel<T> {
    type Output = Self;

    #[inline]
    fn neg(self) -> Self::Output {
        Self(-self.0)
    }
}

impl<T: UnitScalar> Mul<T> for Decibel<T> {
    type Output = Self;

    #[inline]
    fn mul(self, rhs: T) -> Self::Output {
        Self(self.0 * rhs)
    }
}

impl<T: UnitScalar> MulAssign<T> for Decibel<T> {
    #[inline]
    fn mul_assign(&mut self, rhs: T) {
        self.0 = self.0 * rhs;
    }
}

impl<T: UnitScalar> Div<T> for Decibel<T> {
    type Output = Self;

    #[inline]
    fn div(self, rhs: T) -> Self::Output {
        Self(self.0 / rhs)
    }
}

impl<T: UnitScalar> DivAssign<T> for Decibel<T> {
    #[inline]
    fn div_assign(&mut self, rhs: T) {
        self.0 = self.0 / rhs;
    }
}

/// ```compile_fail
/// use nova_sonometry::{Amplitude, Power};
/// let _ = Amplitude::new(2.0_f64) * Power::new(4.0_f64);
/// ```
#[cfg(doctest)]
mod compile_fail_examples {}

#[cfg(test)]
mod tests {
    use super::{Amplitude, Decibel, Power};

    fn assert_close_f32(a: f32, b: f32, eps: f32) {
        assert!((a - b).abs() <= eps, "expected {b}, got {a} (eps {eps})");
    }

    fn assert_close_f64(a: f64, b: f64, eps: f64) {
        assert!((a - b).abs() <= eps, "expected {b}, got {a} (eps {eps})");
    }

    #[test]
    fn known_references_f32() {
        assert_close_f32(Amplitude::unity().to_decibel().get(), 0.0, 1e-6);
        assert_close_f32(Decibel::zero().to_amplitude().get(), 1.0, 1e-6);
        assert_close_f32(Amplitude::new(0.5_f32).to_decibel().get(), -6.0206, 1e-4);
        assert_close_f32(Amplitude::new(2.0_f32).to_decibel().get(), 6.0206, 1e-4);
        assert_close_f32(Amplitude::new(0.1_f32).to_decibel().get(), -20.0, 1e-5);
        assert_close_f32(Amplitude::new(0.01_f32).to_decibel().get(), -40.0, 1e-4);
        assert_close_f32(Decibel::new(-20.0_f32).to_amplitude().get(), 0.1, 1e-6);
        assert_close_f32(Decibel::new(20.0_f32).to_amplitude().get(), 10.0, 1e-5);
    }

    #[test]
    fn known_references_f64() {
        assert_close_f64(Amplitude::unity().to_decibel().get(), 0.0, 1e-12);
        assert_close_f64(Decibel::zero().to_amplitude().get(), 1.0, 1e-12);
        assert_close_f64(
            Amplitude::new(0.5_f64).to_decibel().get(),
            -6.020599913279624,
            1e-12,
        );
        assert_close_f64(
            Amplitude::new(2.0_f64).to_decibel().get(),
            6.020599913279624,
            1e-12,
        );
        assert_close_f64(Amplitude::new(0.1_f64).to_decibel().get(), -20.0, 1e-12);
        assert_close_f64(Decibel::new(-40.0_f64).to_amplitude().get(), 0.01, 1e-12);
    }

    #[test]
    fn avoids_neg_infinity_and_nan() {
        assert_eq!(Amplitude::zero().to_decibel(), Decibel::new(f32::MIN));
        assert_eq!(
            Amplitude::new(-1.0_f32).to_decibel(),
            Decibel::new(f32::MIN)
        );
        assert_eq!(Decibel::new(f32::MIN).to_amplitude(), Amplitude::zero());

        assert_eq!(Amplitude::zero().to_decibel(), Decibel::new(f64::MIN));
        assert_eq!(
            Amplitude::new(-1.0_f64).to_decibel(),
            Decibel::new(f64::MIN)
        );
        assert_eq!(Decibel::new(f64::MIN).to_amplitude(), Amplitude::zero());
    }

    #[test]
    fn round_trips() {
        for &amp in &[0.001_f32, 0.1, 0.25, 0.5, 1.0, 1.5, 2.0, 10.0] {
            let db = Decibel::from(Amplitude::new(amp));
            let back = Amplitude::from(db);
            assert_close_f32(back.get(), amp, amp * 1e-5);
        }

        for &db in &[-96.0_f64, -60.0, -20.0, -6.0, 0.0, 6.0, 24.0] {
            let amp = Amplitude::from_decibel(Decibel::new(db));
            let back = Decibel::from_amplitude(amp);
            assert_close_f64(back.get(), db, 1e-11);
        }
    }

    #[test]
    fn arithmetic_ops() {
        let mut amp = Amplitude::new(2.0_f64);
        amp *= Amplitude::new(3.0);
        assert_close_f64(amp.get(), 6.0, 1e-12);
        amp /= Amplitude::new(2.0);
        assert_close_f64(amp.get(), 3.0, 1e-12);
        assert_close_f64(
            (Amplitude::new(2.0_f64) * Amplitude::new(4.0)).get(),
            8.0,
            1e-12,
        );
        assert_close_f64(
            (Amplitude::new(8.0_f64) / Amplitude::new(4.0)).get(),
            2.0,
            1e-12,
        );

        let mut db = Decibel::new(-6.0_f64);
        db += Decibel::new(3.0);
        assert_close_f64(db.get(), -3.0, 1e-12);
        db -= Decibel::new(9.0);
        assert_close_f64(db.get(), -12.0, 1e-12);
        assert_close_f64(
            (Decibel::new(-6.0_f64) + Decibel::new(6.0)).get(),
            0.0,
            1e-12,
        );
        assert_close_f64(
            (Decibel::new(3.0_f64) - Decibel::new(9.0)).get(),
            -6.0,
            1e-12,
        );
        assert_close_f64((-Decibel::new(6.0_f64)).get(), -6.0, 1e-12);

        assert_close_f64((Amplitude::new(2.0_f64) * 3.0).get(), 6.0, 1e-12);
        assert_close_f64((Amplitude::new(6.0_f64) / 3.0).get(), 2.0, 1e-12);
        let mut amp_scaled = Amplitude::new(2.0_f64);
        amp_scaled *= 3.0;
        amp_scaled /= 2.0;
        assert_close_f64(amp_scaled.get(), 3.0, 1e-12);

        assert_close_f64((Decibel::new(-6.0_f64) * 2.0).get(), -12.0, 1e-12);
        assert_close_f64((Decibel::new(-12.0_f64) / 2.0).get(), -6.0, 1e-12);
        let mut db_scaled = Decibel::new(-6.0_f64);
        db_scaled *= 2.0;
        db_scaled /= 4.0;
        assert_close_f64(db_scaled.get(), -3.0, 1e-12);
    }

    #[test]
    fn power_conversions_and_ops() {
        assert_close_f64(Power::unity().to_decibel().get(), 0.0, 1e-12);
        assert_close_f64(Power::new(0.1_f64).to_decibel().get(), -10.0, 1e-12);
        assert_close_f64(Power::new(0.01_f64).to_decibel().get(), -20.0, 1e-12);
        assert_close_f64(Decibel::new(-10.0_f64).to_power().get(), 0.1, 1e-12);
        assert_close_f64(Power::new(0.25_f64).to_amplitude().get(), 0.5, 1e-12);
        assert_close_f64(Amplitude::new(0.5_f64).to_power().get(), 0.25, 1e-12);
        assert_eq!(Power::zero().to_decibel(), Decibel::new(f64::MIN));
        assert_eq!(Power::new(-1.0_f32).to_decibel(), Decibel::new(f32::MIN));
        assert_close_f64(
            Power::from(Decibel::from(Power::new(4.0_f64))).get(),
            4.0,
            1e-12,
        );

        let mut p = Power::new(2.0_f64);
        p *= Power::new(3.0);
        p /= Power::new(1.5);
        assert_close_f64(p.get(), 4.0, 1e-12);

        assert_close_f64((Power::new(2.0_f64) * 3.0).get(), 6.0, 1e-12);
        assert_close_f64((Power::new(6.0_f64) / 3.0).get(), 2.0, 1e-12);
        let mut p_scaled = Power::new(2.0_f64);
        p_scaled *= 3.0;
        p_scaled /= 2.0;
        assert_close_f64(p_scaled.get(), 3.0, 1e-12);
    }

    #[cfg(feature = "wide")]
    #[test]
    fn wide_simd_conversions() {
        use wide::{f32x4, f32x8, f64x2, f64x4};

        let a4 = Amplitude::new(f32x4::from([0.0, -1.0, 0.5, 1.0]));
        let d4 = a4.to_decibel().get().to_array();
        assert_eq!(d4[0], f32::MIN);
        assert_eq!(d4[1], f32::MIN);
        assert_close_f32(d4[2], -6.0206, 1e-4);
        assert_close_f32(d4[3], 0.0, 1e-6);

        let a8 = Amplitude::new(f32x8::from([0.0, 0.01, 0.1, 0.5, 1.0, 2.0, 10.0, -2.0]));
        let d8 = a8.to_decibel().get().to_array();
        assert_eq!(d8[0], f32::MIN);
        assert_close_f32(d8[1], -40.0, 1e-4);
        assert_close_f32(d8[2], -20.0, 1e-4);
        assert_close_f32(d8[3], -6.0206, 1e-4);
        assert_close_f32(d8[4], 0.0, 1e-6);
        assert_close_f32(d8[5], 6.0206, 1e-4);
        assert_close_f32(d8[6], 20.0, 1e-4);
        assert_eq!(d8[7], f32::MIN);

        let a2 = Amplitude::new(f64x2::from([0.5, 2.0]));
        let d2 = a2.to_decibel();
        let back2 = d2.to_amplitude().get().to_array();
        assert_close_f64(back2[0], 0.5, 1e-12);
        assert_close_f64(back2[1], 2.0, 1e-12);

        let d4_64 = Decibel::new(f64x4::from([f64::MIN, -20.0, 0.0, 20.0]));
        let a4_64 = d4_64.to_amplitude().get().to_array();
        assert_eq!(a4_64[0], 0.0);
        assert_close_f64(a4_64[1], 0.1, 1e-12);
        assert_close_f64(a4_64[2], 1.0, 1e-12);
        assert_close_f64(a4_64[3], 10.0, 1e-12);
    }

    #[cfg(feature = "portable-simd")]
    #[test]
    fn portable_simd_conversions() {
        use core::simd::{f32x4, f64x2};

        let a4 = Amplitude::new(f32x4::from_array([0.0, -1.0, 0.5, 1.0]));
        let d4 = a4.to_decibel().get().to_array();
        assert_eq!(d4[0], f32::MIN);
        assert_eq!(d4[1], f32::MIN);
        assert_close_f32(d4[2], -6.0206, 1e-4);
        assert_close_f32(d4[3], 0.0, 1e-6);

        let a2 = Amplitude::new(f64x2::from_array([0.1, 10.0]));
        let back2 = a2.to_decibel().to_amplitude().get().to_array();
        assert_close_f64(back2[0], 0.1, 1e-12);
        assert_close_f64(back2[1], 10.0, 1e-12);
    }

    #[cfg(feature = "serde")]
    #[test]
    fn serde_round_trips() {
        let amp = Amplitude::new(0.5_f64);
        assert_eq!(serde_json::to_string(&amp).unwrap(), "0.5");
        assert_eq!(serde_json::from_str::<Amplitude<f64>>("0.5").unwrap(), amp);

        let db = Decibel::new(-6.5_f32);
        assert_eq!(
            serde_json::from_str::<Decibel<f32>>(&serde_json::to_string(&db).unwrap()).unwrap(),
            db
        );

        let power = Power::new(0.25_f64);
        assert_eq!(
            serde_json::from_str::<Power<f64>>(&serde_json::to_string(&power).unwrap()).unwrap(),
            power
        );

        assert!(serde_json::from_str::<Amplitude<f64>>("\"loud\"").is_err());
    }

    #[cfg(all(feature = "serde", feature = "wide"))]
    #[test]
    fn serde_wide_round_trip() {
        let amp = Amplitude::new(wide::f32x4::from([0.0, 0.5, 1.0, 2.0]));
        let json = serde_json::to_string(&amp).unwrap();
        assert_eq!(json, "[0.0,0.5,1.0,2.0]");
        assert_eq!(
            serde_json::from_str::<Amplitude<wide::f32x4>>(&json).unwrap(),
            amp
        );
    }
}
