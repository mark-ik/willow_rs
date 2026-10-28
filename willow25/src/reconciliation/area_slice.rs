use crate::prelude::*;

#[cfg(feature = "dev")]
use arbitrary::Arbitrary;
use core::cmp::Ordering::{self, Equal, Greater, Less};
use order_theory::{
    GreatestElement, LeastElement, PredecessorExceptForLeast, SuccessorExceptForGreatest,
    TryPredecessor, TrySuccessor,
};

/// A value comprising of the [`Timestamp`], [`Path`], and [`SubspaceId`] of an [`Entry`] which
/// compares according to the [reconciliation order](https://willowprotocol.org/specs/grouping-entries/index.html#reconciliation_order).
#[derive(Debug, Eq, Ord, Clone, Hash)]
#[cfg_attr(feature = "dev", derive(Arbitrary))]
pub struct ReconciliationIndex(Timestamp, Path, SubspaceId);

impl ReconciliationIndex {
    /// Construct a new [`ReconciliationIndex`] from its constituent parts.
    pub fn new(timestamp: Timestamp, path: Path, subspace_id: SubspaceId) -> Self {
        Self(timestamp, path, subspace_id)
    }

    pub fn from_timestamp(timestamp: Timestamp) -> Self {
        Self(timestamp, Path::least(), SubspaceId::least())
    }
}

impl<C: Coordinatelike> PartialEq<C> for ReconciliationIndex {
    fn eq(&self, other: &C) -> bool {
        self.0 == other.timestamp() && self.1 == *other.path() && self.2 == *other.subspace_id()
    }
}

impl<C: Coordinatelike> PartialOrd<C> for ReconciliationIndex {
    fn partial_cmp(&self, other: &C) -> Option<Ordering> {
        Some(
            self.timestamp().cmp(&other.timestamp()).then(
                self.path()
                    .cmp(other.path())
                    .then(self.subspace_id().cmp(other.subspace_id())),
            ),
        )
    }
}

impl Keylike for ReconciliationIndex {
    fn subspace_id(&self) -> &SubspaceId {
        &self.2
    }

    fn path(&self) -> &Path {
        &self.1
    }
}

impl Coordinatelike for ReconciliationIndex {
    fn timestamp(&self) -> Timestamp {
        self.0
    }
}

impl From<(Timestamp, Path, SubspaceId)> for ReconciliationIndex {
    fn from(value: (Timestamp, Path, SubspaceId)) -> Self {
        ReconciliationIndex(value.0, value.1, value.2)
    }
}

impl GreatestElement for ReconciliationIndex {
    fn greatest() -> Self {
        (
            Timestamp::greatest(),
            Path::greatest(),
            SubspaceId::greatest(),
        )
            .into()
    }
}

impl TrySuccessor for ReconciliationIndex {
    fn try_successor(&self) -> Option<Self> {
        if let Some(subspace_id) = self.2.try_successor() {
            return Some(ReconciliationIndex(self.0, self.1.clone(), subspace_id));
        }

        if let Some(path) = self.1.try_successor() {
            return Some(ReconciliationIndex(self.0, path, SubspaceId::least()));
        }

        if let Some(timestamp) = self.0.try_successor() {
            return Some(ReconciliationIndex(
                timestamp,
                Path::least(),
                SubspaceId::least(),
            ));
        }

        None
    }
}

impl SuccessorExceptForGreatest for ReconciliationIndex {}

impl LeastElement for ReconciliationIndex {
    fn least() -> Self {
        (Timestamp::least(), Path::least(), SubspaceId::least()).into()
    }
}

impl TryPredecessor for ReconciliationIndex {
    fn try_predecessor(&self) -> Option<Self> {
        if let Some(subspace_id) = self.2.try_predecessor() {
            return Some((self.0, self.1.clone(), subspace_id).into());
        }

        if let Some(path) = self.1.try_predecessor() {
            return Some((self.0, path, SubspaceId::greatest()).into());
        }

        if let Some(timestamp) = self.0.try_predecessor() {
            return Some((timestamp, Path::greatest(), SubspaceId::greatest()).into());
        }

        None
    }
}

impl PredecessorExceptForLeast for ReconciliationIndex {}

/// A range over the [reconciliation order](https://willowprotocol.org/specs/grouping-entries/index.html#reconciliation_order) of [`Entries`](Entry).
pub type ReconciliationRange = WillowRange<ReconciliationIndex>;

impl Default for ReconciliationRange {
    fn default() -> Self {
        ReconciliationRange::full()
    }
}

impl Grouping for ReconciliationRange {
    fn includes<Coord>(&self, coord: &Coord) -> bool
    where
        Coord: Coordinatelike + ?Sized,
    {
        let ReconciliationIndex(timestamp, path, subspace_id) = self.start();

        // Run through conditions until we find a reason to exclude the coordinate:
        // Per https://willowprotocol.org/specs/grouping-entries/index.html#ReconciliationRangeStart
        match coord.timestamp().cmp(timestamp) {
            // included if coordinate timestamp greater than start timestamp OR...
            Less => return false,
            // if coordinate timestamp equal to start timestamp AND...
            Equal => match coord.path().cmp(path) {
                // coordinate path greater than start path OR...
                Less => return false,
                // coordinate timestamp and path equal to start timestamp and path AND
                // coordinate subspace id greater than or equal to start subspace id
                Equal if coord.subspace_id() < subspace_id => return false,
                _ => {}
            },
            _ => {}
        }

        // If here, we have failed to decide inclusion based on the start of the range,
        // so decided based on the end, per https://willowprotocol.org/specs/grouping-entries/index.html#ReconciliationRangeEnd

        match self.end() {
            // If the range is open, there is no further work to do, the coordinate is included
            None => true,
            // If the range is closed
            Some(ReconciliationIndex(timestamp, path, subspace_id)) => {
                match coord.timestamp().cmp(timestamp) {
                    // The coordinate timestamp must be less than or equal to the end timestamp,
                    Greater => false,
                    Less => true,
                    Equal => match coord.path().cmp(path) {
                        // If the coordinate timestamp is equal to the end timestamp, the coordinate path
                        // must be less than or equal to the end path
                        Greater => false,
                        Less => true,
                        // If the coordinate timestamp and path are equal to the end timestamp and path,
                        // the the coordinate subspsace id must be less than the end subspace id
                        Equal => coord.subspace_id() < subspace_id,
                    },
                }
            }
        }

        // Expressed "branchlessly", and following the spec "word-for-word":

        // let included_by_start = coord.timestamp() > *timestamp
        //     || (coord.timestamp() == *timestamp && coord.path() > path)
        //     || (coord.timestamp() == *timestamp
        //         && coord.path() == path
        //         && coord.subspace_id() >= subspace_id);

        // let end = self.end();

        // let included_by_end = match end {
        //     Some(end) => {
        //         coord.timestamp() < *timestamp
        //             || (coord.timestamp() == *timestamp && coord.path() < path)
        //             || (coord.timestamp() == *timestamp
        //                 && coord.path() == path
        //                 && coord.subspace_id() < subspace_id)
        //     }
        //     None => true,
        // };

        // included_by_start && included_by_end
    }

    fn intersection(&self, other: &Self) -> Result<Self, EmptyGrouping> {
        self.intersection_willow_range(other)
    }
}

impl ReconciliationRange {
    pub fn from_time_range(times: TimeRange) -> Self {
        let (start, end) = times.into_parts();

        match end {
            Some(end) => ReconciliationRange::new_closed(
                ReconciliationIndex::from_timestamp(start),
                ReconciliationIndex::from_timestamp(end),
            ),
            None => ReconciliationRange::new_open(ReconciliationIndex::from_timestamp(start)),
        }
    }
}

/// An [`Area`]-like [grouping](https://willowprotocol.org/specs/grouping-entries/index.html#grouping_entries) for which the [`TimeRange`] is promoted to a [`ReconciliationRange`].
///
/// [AreaSlices](https://willowprotocol.org/specs/grouping-entries/index.html#area_slices) can be derived directly from an equivalent [`Area`], and can group the corresponding
/// [`Entries`](Entry) of a [`Store`] at finer granularity. This makes them ideal for the implementation of [region based set reconciliation](https://willowprotocol.org/specs/rbsr/index.html#region_based_set_reconciliation)
/// of Willow [`Stores`](Store), which requires that an area be recursively subdivided. They are, however, too expressive for application-level interfaces.
#[derive(Default, Debug, PartialEq, Eq, Clone, Hash)]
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

    /// Returns `true` if `self` is the [full `AreaSlice`](https://willowprotocol.org/specs/grouping-entries/index.html#full_area_slice), else `false`.
    pub fn is_full(&self) -> bool {
        self.subspace.is_none() && self.path().is_empty() && self.reconciliation_range.is_full()
    }

    /// Returns the smallest [`Area`] which [`includes`](Grouping::includes) every [`Entry`] in `self`.
    pub fn enclosing_area(&self) -> Area {
        let start = self.reconciliation_range.start().timestamp();
        let times = match self.reconciliation_range.end() {
            Some(ReconciliationIndex(end, _, _)) if start < *end => {
                TimeRange::new_closed(start, *end)
            }
            Some(&ReconciliationIndex(end, _, _)) => match end.try_successor() {
                None => TimeRange::new_open(start),
                Some(end) => TimeRange::new_closed(start, end),
            },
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

    /// Returns the [`AreaSlice`] which [`includes`](Grouping::includes) exactly the [`Entries`](Entry) included by the given [`Area`].
    pub fn new_from_area(area: &Area) -> Self {
        let subspace = area.subspace().cloned();
        let path = area.path().clone();
        let reconciliation_range = ReconciliationRange::from_time_range(*area.times());
        Self {
            subspace,
            path,
            reconciliation_range,
        }
    }

    /// Returns the [subspace `AreaSlice`](https://willowprotocol.org/specs/grouping-entries/index.html#subspace_area_slice), which
    /// [`includes`](Grouping::includes) exactly the [`Entries`](Entry) within the subspace with the given [`SubspaceId`].
    pub fn new_from_subspace(subspace: SubspaceId) -> Self {
        Self {
            subspace: Some(subspace),
            path: Path::least(),
            reconciliation_range: ReconciliationRange::full(),
        }
    }

    /// Returns the [`AreaSlice`] which [`includes`](Grouping::includes) all [`Entries`](Entry) with a [`Path`] prefixed by the given path.
    pub fn new_from_path(path: Path) -> Self {
        Self {
            subspace: None,
            path,
            reconciliation_range: ReconciliationRange::full(),
        }
    }

    /// Returns the [`AreaSlice`] which includes all [`Entries`](Entry) with a [`Timestamp`] within the given [`TimeRange`].
    pub fn new_from_time_range(times: TimeRange) -> Self {
        let reconciliation_range = ReconciliationRange::from_time_range(times);

        Self {
            subspace: None,
            path: Path::least(),
            reconciliation_range,
        }
    }
}

impl GreatestElement for AreaSlice {
    fn greatest() -> Self {
        AreaSlice::default()
    }
}

impl PartialOrd for AreaSlice {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        let subspace_ordering = match (self.subspace.as_ref(), other.subspace.as_ref()) {
            (None, None) => Some(Equal),
            (Some(_), None) => Some(Less),
            (None, Some(_)) => Some(Greater),
            (Some(s1), Some(s2)) => {
                if s1 == s2 {
                    Some(Equal)
                } else {
                    None
                }
            }
        }?;

        let path_ordering = other.path.prefix_cmp(&self.path)?;

        let range_ordering = self
            .reconciliation_range
            .partial_cmp(&other.reconciliation_range)?;

        if subspace_ordering.is_eq() && path_ordering.is_eq() && range_ordering.is_eq() {
            Some(Equal)
        } else if subspace_ordering.is_le() && path_ordering.is_le() && range_ordering.is_le() {
            Some(Less)
        } else if subspace_ordering.is_ge() && path_ordering.is_ge() && range_ordering.is_ge() {
            Some(Greater)
        } else {
            None
        }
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

/// Compares [`Coordinatelike`] values according to their [reconciliation order](https://willowprotocol.org/specs/grouping-entries/index.html#reconciliation_order).
///
/// Note that this comparison is not meaningful between [`Namespaced`] values (such as [`Entries`](Entry)) of differing [`NamespaceId`].
pub fn reconciliation_cmp<C1: Coordinatelike, C2: Coordinatelike>(a: &C1, b: &C2) -> Ordering {
    a.timestamp().cmp(&b.timestamp()).then(
        a.path()
            .cmp(b.path())
            .then(a.subspace_id().cmp(b.subspace_id())),
    )
}

/// Returns the [`ReconciliationIndex`] composed of the [`Timestamp`], [`Path`], and [`SubspaceId`] of the given coordinate.
pub fn reconciliation_index<C: Coordinatelike>(coord: &C) -> ReconciliationIndex {
    (
        coord.timestamp(),
        coord.path().clone(),
        coord.subspace_id().clone(),
    )
        .into()
}
