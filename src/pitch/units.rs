//! Frequency unit marker types for [`super::Frequency`].

/// Marker trait for physical and normalized frequency units.
pub trait FrequencyUnit: Copy + Clone + core::fmt::Debug + Default {}

/// Cycles per second (Hz).
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Hertz;

/// Normalized frequency in cycles per sample (`f / sample_rate`, Nyquist = `0.5`).
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct CyclesPerSample;

/// Angular normalized frequency in radians per sample (`2π * f / sample_rate`, Nyquist = `π`).
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct RadiansPerSample;

impl FrequencyUnit for Hertz {}
impl FrequencyUnit for CyclesPerSample {}
impl FrequencyUnit for RadiansPerSample {}
