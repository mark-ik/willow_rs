use core::fmt;
use core::ops::RangeBounds;

#[cfg(feature = "dev")]
use arbitrary::Arbitrary;

use order_theory::{
    GreatestElement, LeastElement, LowerSemilattice, SuccessorExceptForGreatest, UpperSemilattice,
};

use willow_data_model::prelude as wdm;

use crate::prelude::*;

wrapper! {
    /// An arbitrary box in the three-dimensional willow space, consisting of a [`SubspaceRange`](super::SubspaceRange), a [`PathRange`](super::PathRange), and a [`TimeRange`](super::TimeRange).
    ///
    /// As an application developer, you probably do not need to interact with 3d ranges, you should prefer [`Areas`](super::Area) — the latter work well with encrypted data, whereas 3d ranges do not define human-meaningful subsets of data when working with encryption.
    ///
    /// ```
    /// use willow25::prelude::*;
    ///
    /// let r = Range3d::new(.., .., ..Timestamp::from(17));
    ///
    /// assert!(r.includes(&(SubspaceId::from([5; 32]), Path::new(), Timestamp::from(9))));
    /// assert_eq!(r.subspaces(), &WillowRange::from(..));
    ///
    /// let r2 = Range3d::new(.., .., Timestamp::from(15)..);
    /// assert_eq!(
    ///     r.intersection(&r2),
    ///     Range3d::new(.., .., Timestamp::from(15)..Timestamp::from(17)),
    /// );
    /// ```
    ///
    /// [Specification](https://willowprotocol.org/specs/grouping-entries/index.html#D3Range)
    #[derive(Clone, Hash, PartialEq, Eq, PartialOrd)]
    #[cfg_attr(feature = "dev", derive(Arbitrary))]
    Range3d; wdm::Range3d<MCL, MCC, MPL, SubspaceId>
}

impl fmt::Debug for Range3d {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}

impl RangeBounds<SubspaceId> for Range3d {
    fn start_bound(&self) -> core::ops::Bound<&SubspaceId> {
        self.0.subspaces().start_bound()
    }

    fn end_bound(&self) -> core::ops::Bound<&SubspaceId> {
        self.0.subspaces().end_bound()
    }
}

impl RangeBounds<Path> for Range3d {
    fn start_bound(&self) -> core::ops::Bound<&Path> {
        self.0.paths().start_bound().map(Into::into)
    }

    fn end_bound(&self) -> core::ops::Bound<&Path> {
        self.0.paths().end_bound().map(Into::into)
    }
}

impl RangeBounds<Timestamp> for Range3d {
    fn start_bound(&self) -> core::ops::Bound<&Timestamp> {
        self.0.times().start_bound()
    }

    fn end_bound(&self) -> core::ops::Bound<&Timestamp> {
        self.0.times().end_bound()
    }
}

impl Range3d {
    /// Creates a new `Range3d` from its constituent [`SubspaceRange`](super::SubspaceRange), [`PathRange`](super::PathRange), and [`TimeRange`](super::TimeRange).
    ///
    /// ```
    /// use willow25::prelude::*;
    ///
    /// let r = Range3d::new(SubspaceId::from([5; 32]).., .., ..Timestamp::from(17));
    ///
    /// assert!(r.includes(&(SubspaceId::from([6; 32]), Path::new(), Timestamp::from(9))));
    /// assert_eq!(r.subspaces(), &WillowRange::from(SubspaceId::from([5; 32])..));
    /// ```
    pub fn new<SR, PR, TR>(subspaces: SR, paths: PR, times: TR) -> Self
    where
        SR: Into<SubspaceRange>,
        PR: Into<PathRange>,
        TR: Into<TimeRange>,
    {
        wdm::Range3d::<MCL, MCC, MPL, SubspaceId>::new(
            subspaces,
            paths.into().map(Into::into),
            times,
        )
        .into()
    }

    /// Returns a reference to the inner [`SubspaceRange`](super::SubspaceRange).
    ///
    /// ```
    /// use willow25::prelude::*;
    ///
    /// let r = Range3d::new(SubspaceId::from([5; 32]).., .., ..Timestamp::from(17));
    /// assert_eq!(r.subspaces(), &SubspaceRange::from(SubspaceId::from([5; 32])..));
    /// ```
    ///
    /// [Definition](https://willowprotocol.org/specs/grouping-entries/index.html#D3RangeSubspace).
    pub fn subspaces(&self) -> &SubspaceRange {
        self.0.subspaces().into()
    }

    /// Returns a reference to the inner [`PathRange`](super::PathRange).
    ///
    /// ```
    /// use willow25::prelude::*;
    ///
    /// let r = Range3d::new(SubspaceId::from([5; 32]).., .., ..Timestamp::from(17));
    /// assert_eq!(r.paths(), &WillowRange::full());
    /// ```
    ///
    /// [Definition](https://willowprotocol.org/specs/grouping-entries/index.html#D3RangePath).
    pub fn paths(&self) -> &PathRange {
        unsafe { self.0.paths().cast() }
    }

    /// Returns a reference to the inner [`TimeRange`](super::TimeRange).
    ///
    /// ```
    /// use willow25::prelude::*;
    ///
    /// let r = Range3d::new(SubspaceId::from([5; 32]).., .., ..Timestamp::from(17));
    /// assert_eq!(r.times(), &WillowRange::from(..Timestamp::from(17)));
    /// ```
    ///
    /// [Definition](https://willowprotocol.org/specs/grouping-entries/index.html#D3RangeTime).
    pub fn times(&self) -> &TimeRange {
        self.0.times()
    }

    /// Sets the inner [`SubspaceRange`](super::SubspaceRange).
    pub fn set_subspaces<SR>(&mut self, new_range: SR)
    where
        SR: Into<SubspaceRange>,
    {
        self.0.set_subspaces(new_range);
    }

    /// Sets the inner [`PathRange`](super::PathRange).
    pub fn set_paths<PR>(&mut self, new_range: PR)
    where
        PR: Into<PathRange>,
    {
        self.0.set_paths(new_range.into().map(Into::into));
    }

    /// Sets the inner [`TimeRange`](super::TimeRange).
    pub fn set_times<TR>(&mut self, new_range: TR)
    where
        TR: Into<TimeRange>,
    {
        self.0.set_times(new_range)
    }

    /// Returns whether the [`intersection`](Range3d::intersection) of `self` and `other` [includes](Range3d::includes) the given value.
    ///
    /// More efficient than actually creating the intersection and then calling [`includes`](Range3d::includes).
    ///
    /// ```
    /// use willow25::prelude::*;
    ///
    /// let r1 = Range3d::new(.., .., ..Timestamp::from(17));
    /// let r2 = Range3d::new(.., .., Timestamp::from(12)..);
    ///
    /// assert!(r1.does_intersection_include_value(&r2, &(SubspaceId::from([5; 32]), Path::new(), Timestamp::from(14))));
    /// assert!(!r1.does_intersection_include_value(&r2, &(SubspaceId::from([5; 32]), Path::new(), Timestamp::from(9))));
    /// assert!(!r1.does_intersection_include_value(&r2, &(SubspaceId::from([5; 32]), Path::new(), Timestamp::from(25))));
    /// ```
    pub fn does_intersection_include_value<Coord>(&self, other: &Self, coord: &Coord) -> bool
    where
        Coord: Coordinatelike,
    {
        self.0.does_intersection_include_value(other.into(), coord)
    }

    /// Returns whether `self` is empty, i.e., whether it [includes](Range3d::includes) no values.
    ///
    /// ```
    /// use willow25::prelude::*;
    ///
    /// assert!(!Range3d::new(.., .., ..Timestamp::from(17)).is_empty());
    /// assert!(Range3d::new(.., .., Timestamp::from(17)..Timestamp::from(17)).is_empty());
    /// ```
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// Returns an empty 3d range.
    ///
    /// ```
    /// use willow25::prelude::*;
    ///
    /// assert!(Range3d::empty().is_empty());
    /// ```
    pub fn empty() -> Self {
        Self::least()
    }

    /// Returns whether `self` [includes](https://willowprotocol.org/specs/grouping-entries/index.html#d3_range_include) the given [`Coordinatelike`].
    ///
    /// ```
    /// use willow25::prelude::*;
    ///
    /// let r = Range3d::new(.., .., ..Timestamp::from(17));
    ///
    /// assert!(r.includes(&(SubspaceId::from([5; 32]), Path::new(), Timestamp::from(9))));
    /// assert!(!r.includes(&(SubspaceId::from([5; 32]), Path::new(), Timestamp::from(49))));
    /// ```
    #[doc(alias = "contains")]
    pub fn includes<Coord>(&self, coord: &Coord) -> bool
    where
        Coord: Coordinatelike,
    {
        self.0.includes(coord)
    }

    /// Returns whether every possible item that is [included](Range3d::includes) in `other` is also [included](Range3d::includes) in `self`.
    ///
    /// This method is equivalent to checking whether `self >= other`.
    ///
    /// ```
    /// use willow25::prelude::*;
    ///
    /// let r1 = Range3d::new(.., .., ..Timestamp::from(17));
    /// let r2 = Range3d::new(.., .., ..Timestamp::from(15));
    /// let r3 = Range3d::new(.., .., Timestamp::from(15)..);
    ///
    /// assert!(r1.includes_range_3d(&r1));
    /// assert!(r1.includes_range_3d(&r2));
    /// assert!(!r1.includes_range_3d(&r3));
    /// ```
    #[doc(alias = "contains_range_3d")]
    pub fn includes_range_3d(&self, other: &Self) -> bool {
        self.0.includes_range_3d(other.into())
    }

    /// Returns whether every possible item that is [included](Range3d::includes) in `other` is also [included](Range3d::includes) in `self` and there exists at least one item [included](Range3d::includes) in `self` but not [included](Range3d::includes) in `other`.
    ///
    /// This method is equivalent to checking whether `self > other`.
    ///
    /// ```
    /// use willow25::prelude::*;
    ///
    /// let r1 = Range3d::new(.., .., ..Timestamp::from(17));
    /// let r2 = Range3d::new(.., .., ..Timestamp::from(15));
    /// let r3 = Range3d::new(.., .., Timestamp::from(15)..);
    ///
    /// assert!(!r1.strictly_includes_range_3d(&r1));
    /// assert!(r1.strictly_includes_range_3d(&r2));
    /// assert!(!r1.strictly_includes_range_3d(&r3));
    /// ```
    #[doc(alias = "strictly_contains_range_3d")]
    pub fn strictly_includes_range_3d(&self, other: &Self) -> bool {
        self.0.strictly_includes_range_3d(other.into())
    }

    /// Returns the intersection of `self` and `other`, i.e., the [`Range3d`] which [includes](Range3d::includes) exactly those values [included](Range3d::includes) in both `self` and `other`.
    ///
    /// This method is equivalent to [`Range3d::greatest_lower_bound`].
    ///
    /// If you want to check whether some value is [included](Range3d::includes) in the intersecion of two ranges, prefer [`Range3d::does_intersection_include_value`] over explicitly constructing the intersection.
    ///
    /// ```
    /// use willow25::prelude::*;
    ///
    /// let r1 = Range3d::new(.., .., ..Timestamp::from(17));
    /// let r2 = Range3d::new(.., .., Timestamp::from(15)..);
    ///
    /// assert_eq!(
    ///     r1.intersection(&r2),
    ///     Range3d::new(.., .., Timestamp::from(15)..Timestamp::from(17)),
    /// );
    /// ```
    #[doc(alias("intersect", "greatest_lower_bound", "glb", "meet"))]
    pub fn intersection(&self, other: &Self) -> Self {
        self.0.intersection(other.into()).into()
    }

    /// Returns the [`Range3d`] which [includes](Range3d::includes) `coord` but no other value.
    ///
    /// ```
    /// use willow25::prelude::*;
    ///
    /// let r = Range3d::singleton(&(SubspaceId::from([5; 32]), Path::new(), Timestamp::from(9)));
    ///
    /// assert!(r.includes(&(SubspaceId::from([5; 32]), Path::new(), Timestamp::from(9))));
    /// assert!(!r.includes(&(SubspaceId::from([5; 32]), Path::new(), Timestamp::from(10))));
    /// ```
    pub fn singleton<Coord>(coord: &Coord) -> Self
    where
        Coord: Coordinatelike,
    {
        wdm::Range3d::<MCL, MCC, MPL, SubspaceId>::singleton(coord).into()
    }

    /// Returns the `Range3d` which [includes](Range3d::includes) every [coordinate](Coordinatelike).
    ///
    /// ```
    /// use willow25::prelude::*;
    ///
    /// let r = Range3d::full();
    ///
    /// assert!(r.includes(&(SubspaceId::from([5; 32]), Path::new(), Timestamp::from(9))));
    /// assert!(r.includes(&(SubspaceId::from([5; 32]), Path::new(), Timestamp::from(10))));
    /// ```
    pub fn full() -> Self {
        wdm::Range3d::<MCL, MCC, MPL, SubspaceId>::full().into()
    }

    /// Returns whether `self` is the full 3d range, i.e., the 3d range which [includes](Range3d::includes) every [coordinate](Coordinatelike).
    ///
    /// ```
    /// use willow25::prelude::*;
    ///
    /// assert!(Range3d::full().is_full());
    /// assert!(!Range3d::new(.., .., ..Timestamp::from(17)).is_full());
    /// ```
    pub fn is_full(&self) -> bool {
        self.0.is_full()
    }
}

impl LeastElement for Range3d {
    fn least() -> Self {
        wdm::Range3d::<MCL, MCC, MPL, SubspaceId>::least().into()
    }
}

impl GreatestElement for Range3d {
    fn greatest() -> Self {
        wdm::Range3d::<MCL, MCC, MPL, SubspaceId>::greatest().into()
    }
}

impl LowerSemilattice for Range3d {
    fn greatest_lower_bound(&self, other: &Self) -> Self {
        self.0.greatest_lower_bound(other.into()).into()
    }
}

impl UpperSemilattice for Range3d {
    fn least_upper_bound(&self, other: &Self) -> Self {
        self.0.least_upper_bound(other.into()).into()
    }
}
