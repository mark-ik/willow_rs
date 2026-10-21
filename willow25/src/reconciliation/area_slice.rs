use crate::prelude::*;

#[cfg(feature = "dev")]
use arbitrary::Arbitrary;
use core::cmp::Ordering::{self, Equal, Greater, Less};
use order_theory::{GreatestElement, LeastElement};

//TODO: If we define a dedicated ReconciliationDiscriminant (ew, name) struct,
// we can make use of order theory traits. Onto the to-do list it goes.
#[derive(Debug, PartialEq, Eq, PartialOrd, Ord, Clone)]
#[cfg_attr(feature = "dev", derive(Arbitrary))]
pub struct ReconciliationIndex(Timestamp, Path, SubspaceId);

impl ReconciliationIndex {
    pub fn new(timestamp: Timestamp, path: Path, subspace_id: SubspaceId) -> Self {
        Self(timestamp, path, subspace_id)
    }

    pub fn timestamp(&self) -> Timestamp {
        self.0
    }

    pub fn path(&self) -> &Path {
        &self.1
    }

    pub fn subspace_id(&self) -> &SubspaceId {
        &self.2
    }
}

impl From<Timestamp> for ReconciliationIndex {
    fn from(value: Timestamp) -> Self {
        Self(value, Path::least(), SubspaceId::least())
    }
}

impl From<(Timestamp, Path, SubspaceId)> for ReconciliationIndex {
    fn from(value: (Timestamp, Path, SubspaceId)) -> Self {
        ReconciliationIndex(value.0, value.1, value.2)
    }
}

/// A range over the [reconciliation order](https://willowprotocol.org/specs/grouping-entries/index.html#reconciliation_order) of [`Entries`](Entry).
pub type ReconciliationRange = WillowRange<ReconciliationIndex>;

impl Default for ReconciliationRange {
    fn default() -> Self {
        ReconciliationRange::Open(ReconciliationIndex(
            Timestamp::least(),
            Path::least(),
            SubspaceId::least(),
        ))
    }
}

impl Grouping for ReconciliationRange {
    fn includes<Coord>(&self, coord: &Coord) -> bool
    where
        Coord: Coordinatelike + ?Sized,
    {
        let ReconciliationIndex(timestamp, path, subspace_id) = self.start();

        // TODO: Oh my god write this better
        match coord.timestamp().cmp(timestamp) {
            Less => return false,
            Equal => match coord.path().cmp(path) {
                Less => return false,
                Equal if coord.subspace_id() < subspace_id => return false,
                _ => {}
            },
            _ => {}
        }

        match self.end() {
            Some(ReconciliationIndex(timestamp, path, subspace_id)) => {
                match coord.timestamp().cmp(timestamp) {
                    Greater => false,
                    Equal => match coord.path().cmp(path) {
                        Greater => false,
                        Equal => coord.subspace_id() < subspace_id,
                        Less => true,
                    },
                    Less => true,
                }
            }
            None => true,
        }
    }

    fn intersection(&self, other: &Self) -> Result<Self, EmptyGrouping> {
        self.intersection_willow_range(other)
    }
}

impl From<TimeRange> for ReconciliationRange {
    fn from(value: TimeRange) -> Self {
        let (start, end) = value.into_parts();
        let start = start.into();
        match end {
            Some(end) => ReconciliationRange::new_closed(start, end.into()),
            None => ReconciliationRange::new_open(start),
        }
    }
}

/// An [`Area`]-like [grouping](https://willowprotocol.org/specs/grouping-entries/index.html#grouping_entries) for which the [`TimeRange`] is promoted to a [`ReconciliationRange`].
///
/// [AreaSlices](https://willowprotocol.org/specs/grouping-entries/index.html#area_slices) can be derived directly from an equivalent [`Area`], and can group the corresponding
/// [`Entries`](Entry) of a [`Store`] at finer granularity. This makes them ideal for the implementation of [region based set reconciliation](https://willowprotocol.org/specs/rbsr/index.html#region_based_set_reconciliation)
/// of Willow [`Stores`](Store), which requires that an area be recursively subdivided. They are, however, too expressive for application-level interfaces.
#[derive(Default, Debug, PartialEq, Eq, Clone)]
#[cfg_attr(feature = "dev", derive(Arbitrary))]
pub struct AreaSlice {
    subspace: Option<SubspaceId>,
    path: Path,
    reconciliation_range: ReconciliationRange,
}

impl AreaSlice {
    /// Constructs a new [`AreaSlice`] which includes [`Entries`](Entry) from either one specific [`Subspace`](SubspaceId) or arbitrary subspaces,
    /// whose [`Paths`](Path) are prefixed by the given `path`, and which fall into the given [`ReconciliationRange`].
    pub fn new(
        subspace: Option<SubspaceId>,
        path: Path,
        reconciliation_range: ReconciliationRange,
    ) -> Self {
        Self {
            subspace,
            path,
            reconciliation_range,
        }
    }

    /// Returns the [full `AreaSlice`](https://willowprotocol.org/specs/grouping-entries/index.html#full_area_slice), which [`includes`](Grouping::includes) every [`Entry`] of a given [`Namespace`](NamespaceId).
    pub fn full() -> Self {
        AreaSlice::default()
    }

    /// Returns the smallest [`Area`] which [`includes`](Grouping::includes) every [`Entry`] in `self`.
    pub fn enclosing_area(&self) -> Area {
        let start = self.reconciliation_range.start().timestamp();
        let times = match self.reconciliation_range.end() {
            Some(ReconciliationIndex(end, _, _)) => TimeRange::new_closed(start, *end),
            None => TimeRange::new_open(start),
        };
        Area::new(self.subspace.clone(), self.path.clone(), times)
    }

    /// Returns the [`SubspaceId`] of all [`Entries`](Entry) included in `self`, if there is any such subspace.
    pub fn subspace_id(&self) -> Option<&SubspaceId> {
        self.subspace.as_ref()
    }

    /// Returns the [`Path`] prefixing all [`Entries`](Entry) included in `self`.
    pub fn path(&self) -> &Path {
        &self.path
    }

    /// Returns the [`ReconciliationRange`] covered by `self` within the [`subspace`](AreaSlice::subspace_id) and [`path`](AreaSlice::path) of `self`.
    pub fn reconciliation_range(&self) -> &ReconciliationRange {
        &self.reconciliation_range
    }
}

impl GreatestElement for AreaSlice {
    fn greatest() -> Self {
        AreaSlice::default()
    }
}

impl From<Area> for AreaSlice {
    fn from(value: Area) -> Self {
        let subspace = value.subspace().cloned();
        let path = value.path().clone();
        let reconciliation_range = value.times().clone().into();
        Self {
            subspace,
            path,
            reconciliation_range,
        }
    }
}

impl From<Path> for AreaSlice {
    fn from(value: Path) -> Self {
        AreaSlice {
            subspace: None,
            path: value,
            reconciliation_range: ReconciliationRange::default(),
        }
    }
}

impl From<TimeRange> for AreaSlice {
    fn from(value: TimeRange) -> Self {
        let reconciliation_range = value.into();
        AreaSlice {
            subspace: None,
            path: Path::least(),
            reconciliation_range,
        }
    }
}

impl PartialOrd for AreaSlice {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        if self == other {
            return Some(Ordering::Equal);
        }

        match (self.subspace.as_ref(), other.subspace.as_ref()) {
            (Some(a), Some(b)) if a != b => return None,
            (None, Some(_)) if !self.path.is_prefix_of(&other.path) => return None,
            (Some(_), None) if !other.path.is_prefix_of(&self.path) => return None,
            _ => {}
        }

        self.reconciliation_range
            .partial_cmp(&other.reconciliation_range)
    }
}

impl Grouping for AreaSlice {
    fn includes<Coord>(&self, coord: &Coord) -> bool
    where
        Coord: Coordinatelike + ?Sized,
    {
        subspace_includes_subspace(self.subspace.as_ref(), Some(coord.subspace_id()))
            && self.path.is_prefix_of(coord.path())
            && self.reconciliation_range.includes(coord)
    }

    fn intersection(&self, other: &Self) -> Result<Self, EmptyGrouping> {
        let path = if !self.path.is_related_to(&other.path) {
            return Err(EmptyGrouping);
        } else {
            self.path.clone().max(other.path.clone())
        };

        let subspace = match (self.subspace.as_ref(), other.subspace.as_ref()) {
            (Some(a), Some(b)) if a != b => return Err(EmptyGrouping),
            (a, b) => a.max(b).cloned(),
        };

        let reconciliation_range = self
            .reconciliation_range
            .intersection(&other.reconciliation_range)?;

        Ok(Self {
            subspace,
            path,
            reconciliation_range,
        })
    }
}
