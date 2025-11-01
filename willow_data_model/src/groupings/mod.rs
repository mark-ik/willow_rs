use crate::prelude::*;

mod willow_range;
use order_theory::BoundedLowerSemilattice;
pub use willow_range::*;

mod range_3d;
pub use range_3d::*;

mod area;
pub use area::*;

mod area_of_interest;
pub use area_of_interest::*;

mod keylike;
pub use keylike::*;

mod coordinatelike;
pub use coordinatelike::*;

/// A [`WillowRange`] of [SubspaceIds](https://willowprotocol.org/specs/data-model/index.html#SubspaceId).
///
/// [TODO example]
///
/// [Specification](https://willowprotocol.org/specs/grouping-entries/index.html#SubspaceRange)
pub type SubspaceRange<S> = WillowRange<S>;

/// A [`WillowRange`] of [Paths](https://willowprotocol.org/specs/data-model/index.html#Path).
///
/// [TODO example]
///
/// [Specification](https://willowprotocol.org/specs/grouping-entries/index.html#PathRange)
pub type PathRange<const MCL: usize, const MCC: usize, const MPL: usize> =
    WillowRange<Path<MCL, MCC, MPL>>;

/// A [`WillowRange`] of [Timestamps](https://willowprotocol.org/specs/data-model/index.html#Timestamp).
///
/// [TODO example]
///
/// [Specification](https://willowprotocol.org/specs/grouping-entries/index.html#TimeRange)
pub type TimeRange = WillowRange<Timestamp>;

/// A grouping of entries.
///
/// A grouping describes a set of [`Coordinatelike`] values, with [`Grouping::includes`] providing the membership test. Groupings must form a [`BoundedLowerSemilattice`], with the least element including no values at all, and the partial order corresponding to the subset relation of included values.
pub trait Grouping<const MCL: usize, const MCC: usize, const MPL: usize, S>:
    BoundedLowerSemilattice
{
    /// Returns `true` iff the given [`Coordinatelike`] value is included in this grouping.
    fn wdm_includes<Coord>(&self, coord: &Coord) -> bool
    where
        Coord: Coordinatelike<MCL, MCC, MPL, S> + ?Sized;

    /// Returns `true` iff every value [included](Grouping::includes) in `other` is also [included](Grouping::includes) in `self`.
    fn wdm_includes_grouping(&self, other: &Self) -> bool {
        self >= other
    }

    /// Returns `true` iff every value [included](Grouping::includes) in `other` is also [included](Grouping::includes) in `self` *and* `self` and `other` are not equal.
    fn wdm_strictly_includes_grouping(&self, other: &Self) -> bool {
        self > other
    }

    /// Returns `true` iff the given [`Coordinatelike`] value is [included](Grouping::includes) in the [intersection](Grouping::intersection) of `self` and `other`.
    fn wdm_includes_in_intersection<Coord>(&self, other: &Self, coord: &Coord) -> bool
    where
        Coord: Coordinatelike<MCL, MCC, MPL, S> + ?Sized,
    {
        self.wdm_includes(coord) && other.wdm_includes(coord)
    }

    /// Returns `true` iff `self` [includes](Grouping::includes) no values.
    fn wdm_is_empty(&self) -> bool {
        self.is_least()
    }

    /// Returns a grouping which [includes](Grouping::includes) no values.
    fn wdm_empty() -> Self {
        Self::least()
    }

    /// Returns a grouping which [includes](Grouping::includes) exactly those values [included](Grouping::includes) by both `self` and `other`.
    fn wdm_intersection(&self, other: &Self) -> Self {
        self.greatest_lower_bound(other)
    }
}
