use core::fmt;

use core::ops::{Add, AddAssign, Sub, SubAssign};

#[cfg(feature = "dev")]
use arbitrary::Arbitrary;

#[cfg(feature = "std")]
use hifitime::HifitimeError;
use hifitime::{Duration, Epoch};

/// A [Willow Timestamp](https://willowprotocol.org/specs/data-model/index.html#Timestamp) is a 64-bit unsigned integer, specifying the number of microsections which have elapsed since the J1900 reference epoch (1900-01-01 at noon) according to [International Atomic Time](https://en.wikipedia.org/wiki/International_Atomic_Time) (aka TAI).
///
/// This type is a thin wrapper around `u64` which provides convenient interoperability with the [`hifitime`] crate.
///
/// Use the [`TryFrom`] impls to convert between [`Timestamp`] and the [`hifitime::Epoch`] and [`hifitime::Duration`] types. Use the [`From`] impls to convert from and to `u64` if you need low-level access.
///
/// ```
/// # #[cfg(feature = "std")] {
/// use willow_data_model::prelude::*;
///
/// let now = Timestamp::now().expect("The standard library should provide a valid timestamp");
/// let three_days_later = now + 3.days();
/// assert!(three_days_later > now);
/// # }
/// ```
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Default, Hash, Debug)]
#[cfg_attr(feature = "dev", derive(Arbitrary))]
pub struct Timestamp(u64);

impl fmt::Display for Timestamp {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        Epoch::from(*self).fmt(f)
    }
}

impl From<u64> for Timestamp {
    fn from(value: u64) -> Self {
        Self(value)
    }
}

impl From<Timestamp> for u64 {
    fn from(value: Timestamp) -> Self {
        value.0
    }
}

/// Conversion fails if the resulting timestamp would not fit into a `u64`.
impl TryFrom<Epoch> for Timestamp {
    type Error = <i128 as TryInto<u64>>::Error;

    /// Conversion fails if the resulting timestamp would not fit into a `u64`.
    fn try_from(value: Epoch) -> Result<Self, Self::Error> {
        Ok(Self(
            (value.to_tai_duration().total_nanoseconds() / 1000).try_into()?,
        ))
    }
}

impl From<Timestamp> for Epoch {
    fn from(value: Timestamp) -> Self {
        Epoch::from_duration(Duration::from(value), hifitime::TimeScale::TAI)
    }
}

/// Conversion fails if the resulting timestamp would not fit into a `u64`.
impl TryFrom<Duration> for Timestamp {
    type Error = <i128 as TryInto<u64>>::Error;

    /// Conversion fails if the resulting timestamp would not fit into a `u64`.
    fn try_from(value: Duration) -> Result<Self, Self::Error> {
        Ok(Self((value.total_nanoseconds() / 1000).try_into()?))
    }
}

impl From<Timestamp> for Duration {
    fn from(value: Timestamp) -> Self {
        Duration::from_total_nanoseconds((value.0 as i128) * 1000)
    }
}

impl Timestamp {
    /// Creates the timestamp corresponding to the current instant in time. WARNING: This assumes that the system time returns the time in UTC. Uses [`std::time::SystemTime::now`] under the hood.
    #[cfg(feature = "std")]
    pub fn now() -> Result<Self, HifitimeError> {
        Self::try_from(Epoch::now()?).map_err(|_| HifitimeError::SystemTimeError)
    }
}

impl Add<Duration> for Timestamp {
    type Output = Self;

    fn add(self, rhs: Duration) -> Self::Output {
        (Duration::from(self) + rhs)
            .try_into()
            .expect("Timestamp overflow!")
    }
}

impl AddAssign<Duration> for Timestamp {
    fn add_assign(&mut self, rhs: Duration) {
        *self = *self + rhs;
    }
}

impl Add for Timestamp {
    type Output = Self;

    fn add(self, rhs: Self) -> Self::Output {
        Self(self.0 + rhs.0)
    }
}

impl AddAssign for Timestamp {
    fn add_assign(&mut self, rhs: Self) {
        *self = Self(self.0 + rhs.0);
    }
}

impl Sub<Duration> for Timestamp {
    type Output = Self;

    fn sub(self, rhs: Duration) -> Self::Output {
        (Duration::from(self) - rhs)
            .try_into()
            .expect("Timestamp overflow!")
    }
}

impl SubAssign<Duration> for Timestamp {
    fn sub_assign(&mut self, rhs: Duration) {
        *self = *self - rhs;
    }
}

impl Sub for Timestamp {
    type Output = Self;

    fn sub(self, rhs: Self) -> Self::Output {
        Self(self.0 - rhs.0)
    }
}

impl SubAssign for Timestamp {
    fn sub_assign(&mut self, rhs: Self) {
        *self = Self(self.0 - rhs.0);
    }
}
