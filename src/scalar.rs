//! Numeric abstraction over scalar floats and SIMD vectors.

use core::fmt::Debug;
use core::ops::{Add, Div, Mul, Neg, Sub};

/// Scalar or SIMD floating-point type supported by unit conversions.
pub trait UnitScalar:
    Copy
    + Clone
    + Debug
    + Default
    + Add<Output = Self>
    + Sub<Output = Self>
    + Mul<Output = Self>
    + Div<Output = Self>
    + Neg<Output = Self>
{
    fn from_f64(value: f64) -> Self;
    fn min_finite() -> Self;
    fn max(self, other: Self) -> Self;
    fn sqrt(self) -> Self;
    fn floor(self) -> Self;
    fn select_lt(self, threshold: Self, if_true: Self, if_false: Self) -> Self;
    fn log10(self) -> Self;
    fn log2(self) -> Self;
    fn exp2(self) -> Self;
    fn exp10(self) -> Self;
}

impl UnitScalar for f32 {
    #[inline]
    fn from_f64(value: f64) -> Self {
        value as f32
    }

    #[inline]
    fn min_finite() -> Self {
        f32::MIN
    }

    #[inline]
    fn max(self, other: Self) -> Self {
        f32::max(self, other)
    }

    #[inline]
    fn sqrt(self) -> Self {
        #[cfg(feature = "std")]
        {
            f32::sqrt(self)
        }
        #[cfg(all(not(feature = "std"), feature = "libm"))]
        {
            libm::sqrtf(self)
        }
    }

    #[inline]
    fn floor(self) -> Self {
        #[cfg(feature = "std")]
        {
            f32::floor(self)
        }
        #[cfg(all(not(feature = "std"), feature = "libm"))]
        {
            libm::floorf(self)
        }
    }

    #[inline]
    fn select_lt(self, threshold: Self, if_true: Self, if_false: Self) -> Self {
        if self < threshold { if_true } else { if_false }
    }

    #[inline]
    fn log10(self) -> Self {
        #[cfg(feature = "std")]
        {
            f32::log10(self)
        }
        #[cfg(all(not(feature = "std"), feature = "libm"))]
        {
            libm::log10f(self)
        }
    }

    #[inline]
    fn log2(self) -> Self {
        #[cfg(feature = "std")]
        {
            f32::log2(self)
        }
        #[cfg(all(not(feature = "std"), feature = "libm"))]
        {
            libm::log2f(self)
        }
    }

    #[inline]
    fn exp2(self) -> Self {
        #[cfg(feature = "std")]
        {
            f32::exp2(self)
        }
        #[cfg(all(not(feature = "std"), feature = "libm"))]
        {
            libm::exp2f(self)
        }
    }

    #[inline]
    fn exp10(self) -> Self {
        #[cfg(feature = "std")]
        {
            10.0_f32.powf(self)
        }
        #[cfg(all(not(feature = "std"), feature = "libm"))]
        {
            libm::powf(10.0, self)
        }
    }
}

impl UnitScalar for f64 {
    #[inline]
    fn from_f64(value: f64) -> Self {
        value
    }

    #[inline]
    fn min_finite() -> Self {
        f64::MIN
    }

    #[inline]
    fn max(self, other: Self) -> Self {
        f64::max(self, other)
    }

    #[inline]
    fn sqrt(self) -> Self {
        #[cfg(feature = "std")]
        {
            f64::sqrt(self)
        }
        #[cfg(all(not(feature = "std"), feature = "libm"))]
        {
            libm::sqrt(self)
        }
    }

    #[inline]
    fn floor(self) -> Self {
        #[cfg(feature = "std")]
        {
            f64::floor(self)
        }
        #[cfg(all(not(feature = "std"), feature = "libm"))]
        {
            libm::floor(self)
        }
    }

    #[inline]
    fn select_lt(self, threshold: Self, if_true: Self, if_false: Self) -> Self {
        if self < threshold { if_true } else { if_false }
    }

    #[inline]
    fn log10(self) -> Self {
        #[cfg(feature = "std")]
        {
            f64::log10(self)
        }
        #[cfg(all(not(feature = "std"), feature = "libm"))]
        {
            libm::log10(self)
        }
    }

    #[inline]
    fn log2(self) -> Self {
        #[cfg(feature = "std")]
        {
            f64::log2(self)
        }
        #[cfg(all(not(feature = "std"), feature = "libm"))]
        {
            libm::log2(self)
        }
    }

    #[inline]
    fn exp2(self) -> Self {
        #[cfg(feature = "std")]
        {
            f64::exp2(self)
        }
        #[cfg(all(not(feature = "std"), feature = "libm"))]
        {
            libm::exp2(self)
        }
    }

    #[inline]
    fn exp10(self) -> Self {
        #[cfg(feature = "std")]
        {
            10.0_f64.powf(self)
        }
        #[cfg(all(not(feature = "std"), feature = "libm"))]
        {
            libm::pow(10.0, self)
        }
    }
}

#[cfg(feature = "wide")]
macro_rules! impl_wide_scalar {
    ($vec:ty, $elem:ty) => {
        impl UnitScalar for $vec {
            #[inline]
            fn from_f64(value: f64) -> Self {
                <$vec>::splat(value as $elem)
            }

            #[inline]
            fn min_finite() -> Self {
                <$vec>::splat(<$elem>::MIN)
            }

            #[inline]
            fn max(self, other: Self) -> Self {
                <$vec>::max(self, other)
            }

            #[inline]
            fn sqrt(self) -> Self {
                <$vec>::sqrt(self)
            }

            #[inline]
            fn floor(self) -> Self {
                <$vec>::floor(self)
            }

            #[inline]
            fn select_lt(self, threshold: Self, if_true: Self, if_false: Self) -> Self {
                self.simd_lt(threshold).select(if_true, if_false)
            }

            #[inline]
            fn log10(self) -> Self {
                <$vec>::log10(self)
            }

            #[inline]
            fn log2(self) -> Self {
                <$vec>::log2(self)
            }

            #[inline]
            fn exp2(self) -> Self {
                <$vec>::exp2(self)
            }

            #[inline]
            fn exp10(self) -> Self {
                (self * <$vec>::splat(core::f64::consts::LOG2_10 as $elem)).exp2()
            }
        }
    };
}

#[cfg(feature = "wide")]
impl_wide_scalar!(wide::f32x4, f32);
#[cfg(feature = "wide")]
impl_wide_scalar!(wide::f32x8, f32);
#[cfg(feature = "wide")]
impl_wide_scalar!(wide::f64x2, f64);
#[cfg(feature = "wide")]
impl_wide_scalar!(wide::f64x4, f64);

#[cfg(feature = "portable-simd")]
macro_rules! impl_portable_simd_scalar {
    ($elem:ty, $lanes:expr) => {
        impl UnitScalar for core::simd::Simd<$elem, $lanes> {
            #[inline]
            fn from_f64(value: f64) -> Self {
                Self::splat(value as $elem)
            }

            #[inline]
            fn min_finite() -> Self {
                Self::splat(<$elem>::MIN)
            }

            #[inline]
            fn max(self, other: Self) -> Self {
                use core::simd::num::SimdFloat;
                self.simd_max(other)
            }

            #[inline]
            fn sqrt(self) -> Self {
                Self::from_array(self.to_array().map(<$elem as UnitScalar>::sqrt))
            }

            #[inline]
            fn floor(self) -> Self {
                Self::from_array(self.to_array().map(<$elem as UnitScalar>::floor))
            }

            #[inline]
            fn select_lt(self, threshold: Self, if_true: Self, if_false: Self) -> Self {
                use core::simd::prelude::*;
                self.simd_lt(threshold).select(if_true, if_false)
            }

            #[inline]
            fn log10(self) -> Self {
                Self::from_array(self.to_array().map(<$elem as UnitScalar>::log10))
            }

            #[inline]
            fn log2(self) -> Self {
                Self::from_array(self.to_array().map(<$elem as UnitScalar>::log2))
            }

            #[inline]
            fn exp2(self) -> Self {
                Self::from_array(self.to_array().map(<$elem as UnitScalar>::exp2))
            }

            #[inline]
            fn exp10(self) -> Self {
                Self::from_array(self.to_array().map(<$elem as UnitScalar>::exp10))
            }
        }
    };
}

#[cfg(feature = "portable-simd")]
impl_portable_simd_scalar!(f32, 2);
#[cfg(feature = "portable-simd")]
impl_portable_simd_scalar!(f32, 4);
#[cfg(feature = "portable-simd")]
impl_portable_simd_scalar!(f32, 8);
#[cfg(feature = "portable-simd")]
impl_portable_simd_scalar!(f32, 16);
#[cfg(feature = "portable-simd")]
impl_portable_simd_scalar!(f64, 2);
#[cfg(feature = "portable-simd")]
impl_portable_simd_scalar!(f64, 4);
#[cfg(feature = "portable-simd")]
impl_portable_simd_scalar!(f64, 8);

#[cfg(test)]
mod tests {
    use super::UnitScalar;

    #[test]
    fn scalar_math_f32() {
        assert!((100.0_f32.log10() - 2.0).abs() < 1e-6);
        assert!((8.0_f32.log2() - 3.0).abs() < 1e-6);
        assert!((3.0_f32.exp2() - 8.0).abs() < 1e-6);
        assert!((2.0_f32.exp10() - 100.0).abs() < 1e-4);
        assert_eq!(f32::min_finite(), f32::MIN);
        assert_eq!(f32::NEG_INFINITY.max(f32::min_finite()), f32::MIN);
        assert_eq!(f32::NAN.max(f32::min_finite()), f32::MIN);
        assert!((9.0_f32.sqrt() - 3.0).abs() < 1e-6);
        assert_eq!((-1.2_f32).floor(), -2.0);
        assert_eq!(1.8_f32.floor(), 1.0);
        assert_eq!(0.5_f32.select_lt(1.0, 10.0, 20.0), 10.0);
        assert_eq!(1.5_f32.select_lt(1.0, 10.0, 20.0), 20.0);
    }

    #[test]
    fn scalar_math_f64() {
        assert!((1000.0_f64.log10() - 3.0).abs() < 1e-12);
        assert!((16.0_f64.log2() - 4.0).abs() < 1e-12);
        assert!((4.0_f64.exp2() - 16.0).abs() < 1e-12);
        assert!((3.0_f64.exp10() - 1000.0).abs() < 1e-11);
        assert_eq!(f64::min_finite(), f64::MIN);
        assert_eq!(f64::NEG_INFINITY.max(f64::min_finite()), f64::MIN);
        assert_eq!(f64::NAN.max(f64::min_finite()), f64::MIN);
        assert!((16.0_f64.sqrt() - 4.0).abs() < 1e-12);
        assert_eq!((-1.2_f64).floor(), -2.0);
        assert_eq!(1.8_f64.floor(), 1.0);
        assert_eq!(0.5_f64.select_lt(1.0, 10.0, 20.0), 10.0);
        assert_eq!(1.5_f64.select_lt(1.0, 10.0, 20.0), 20.0);
    }

    #[cfg(feature = "wide")]
    #[test]
    fn scalar_math_wide() {
        use wide::{f32x4, f32x8, f64x2, f64x4};

        let log10_4 = f32x4::from([1.0, 10.0, 100.0, 1000.0]).log10().to_array();
        for (i, expected) in [0.0_f32, 1.0, 2.0, 3.0].into_iter().enumerate() {
            assert!((log10_4[i] - expected).abs() < 1e-5);
        }

        let log2_8 = f32x8::from([1.0, 2.0, 4.0, 8.0, 16.0, 32.0, 64.0, 128.0])
            .log2()
            .to_array();
        for (i, &actual) in log2_8.iter().enumerate() {
            assert!((actual - i as f32).abs() < 1e-5);
        }

        let exp2_4 = f32x4::from([0.0, 1.0, 2.0, 3.0]).exp2().to_array();
        for (i, expected) in [1.0_f32, 2.0, 4.0, 8.0].into_iter().enumerate() {
            assert!((exp2_4[i] - expected).abs() < 1e-5);
        }

        let exp10_2 = f64x2::from([0.0, 3.0]).exp10().to_array();
        assert!((exp10_2[0] - 1.0).abs() < 1e-12);
        assert!((exp10_2[1] - 1000.0).abs() < 1e-11);

        let max_4 = f64x4::from([f64::NEG_INFINITY, f64::NAN, -5.0, 2.0])
            .max(f64x4::min_finite())
            .to_array();
        assert_eq!(max_4[0], f64::MIN);
        assert_eq!(max_4[1], f64::MIN);
        assert_eq!(max_4[2], -5.0);
        assert_eq!(max_4[3], 2.0);

        assert_eq!(
            f32x4::from([1.0, 4.0, 9.0, 16.0]).sqrt().to_array(),
            [1.0, 2.0, 3.0, 4.0]
        );
        assert_eq!(
            f32x4::from([-1.2, -0.1, 0.9, 2.1]).floor().to_array(),
            [-2.0, -1.0, 0.0, 2.0]
        );
        assert_eq!(
            f32x4::from([0.0, 1.0, 2.0, 3.0])
                .select_lt(f32x4::splat(2.0), f32x4::splat(10.0), f32x4::splat(20.0))
                .to_array(),
            [10.0, 10.0, 20.0, 20.0]
        );
    }

    #[cfg(feature = "portable-simd")]
    #[test]
    fn scalar_math_portable_simd() {
        use core::simd::{f32x4, f64x2};

        let log10_4 = f32x4::from_array([1.0, 10.0, 100.0, 1000.0])
            .log10()
            .to_array();
        for (i, expected) in [0.0_f32, 1.0, 2.0, 3.0].into_iter().enumerate() {
            assert!((log10_4[i] - expected).abs() < 1e-5);
        }

        let log2_4 = f32x4::from_array([1.0, 2.0, 4.0, 8.0]).log2().to_array();
        for (i, expected) in [0.0_f32, 1.0, 2.0, 3.0].into_iter().enumerate() {
            assert!((log2_4[i] - expected).abs() < 1e-5);
        }

        let exp2_4 = f32x4::from_array([0.0, 1.0, 2.0, 3.0]).exp2().to_array();
        for (i, expected) in [1.0_f32, 2.0, 4.0, 8.0].into_iter().enumerate() {
            assert!((exp2_4[i] - expected).abs() < 1e-5);
        }

        let exp10_2 = f64x2::from_array([0.0, 3.0]).exp10().to_array();
        assert!((exp10_2[0] - 1.0).abs() < 1e-12);
        assert!((exp10_2[1] - 1000.0).abs() < 1e-11);

        let max_2 = f64x2::from_array([f64::NEG_INFINITY, f64::NAN])
            .max(f64x2::min_finite())
            .to_array();
        assert_eq!(max_2[0], f64::MIN);
        assert_eq!(max_2[1], f64::MIN);

        assert_eq!(f64x2::from_array([4.0, 25.0]).sqrt().to_array(), [2.0, 5.0]);
        assert_eq!(
            f64x2::from_array([-1.2, 1.8]).floor().to_array(),
            [-2.0, 1.0]
        );
        assert_eq!(
            f64x2::from_array([0.5, 2.5])
                .select_lt(f64x2::splat(1.0), f64x2::splat(10.0), f64x2::splat(20.0))
                .to_array(),
            [10.0, 20.0]
        );
    }
}
