use crate::groupings::cmp_subspace;
use crate::prelude::*;

#[cfg(feature = "dev")]
use arbitrary::Arbitrary;
use core::cmp::Ordering::{self, Equal, Greater, Less};
use order_theory::{
    GreatestElement, LeastElement, PredecessorExceptForLeast, SuccessorExceptForGreatest,
    TryPredecessor, TrySuccessor,
};

/// A triplet of a [`Timestamp`], [`Path`], and [`SubspaceId`], with [`Ord`] implemented according
/// to the [reconciliation order](https://willowprotocol.org/specs/grouping-entries/index.html#reconciliation_order).
#[derive(Debug, Eq, Ord, Clone, Hash)]
#[cfg_attr(feature = "dev", derive(Arbitrary))]
pub struct ReconciliationIndex(Timestamp, Path, SubspaceId);

impl ReconciliationIndex {
    /// Construct a new [`ReconciliationIndex`] from its constituent parts.
    pub fn new(timestamp: Timestamp, path: Path, subspace_id: SubspaceId) -> Self {
        Self(timestamp, path, subspace_id)
    }

    /// Returns the [`least`](LeastElement::least) [`ReconciliationIndex`] with the given [`Timestamp`].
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
        Some(reconciliation_cmp(self, other))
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

impl Grouping for ReconciliationRange {
    fn includes<Coord>(&self, coord: &Coord) -> bool
    where
        Coord: Coordinatelike + ?Sized,
    {
        let ReconciliationIndex(timestamp, path, subspace_id) = self.start();

        if coord
            .timestamp()
            .cmp(timestamp)
            .then(coord.path().cmp(path))
            .then(coord.subspace_id().cmp(subspace_id))
            .is_lt()
        {
            return false;
        }

        match self.end() {
            None => true,
            Some(ReconciliationIndex(timestamp, path, subspace_id)) => coord
                .timestamp()
                .cmp(timestamp)
                .then(coord.path().cmp(path))
                .then(coord.subspace_id().cmp(subspace_id))
                .is_lt(),
        }
    }

    fn intersection(&self, other: &Self) -> Result<Self, EmptyGrouping> {
        self.intersection_willow_range(other)
    }
}

impl ReconciliationRange {
    /// Returns the [`ReconciliationRange`] which [`includes`](Grouping::includes) exactly the [`Entries`](Entry) included by the given [`TimeRange`].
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

/// An [`Area`]-like [grouping](https://willowprotocol.org/specs/grouping-entries/index.html#grouping_entries) for which the associated [`TimeRange`] is promoted to a [`ReconciliationRange`].
///
/// [`AreaSlices`](https://willowprotocol.org/specs/grouping-entries/index.html#area_slices) can be derived directly from an equivalent [`Area`], and can group the corresponding
/// [`Entries`](Entry) of a [`Store`] at finer granularity. This makes them ideal for the implementation of [region based set reconciliation](https://willowprotocol.org/specs/rbsr/index.html#region_based_set_reconciliation)
/// of Willow [`Stores`](Store), which requires that an area be recursively subdivided. They are, however, too expressive for application-level interfaces.
///
/// ```
/// use willow25::prelude::*;
///
/// let area = Area::new(None, path!("/ideas"), TimeRange::new_closed(0.into(), 17.into()));
///
/// let reconciliation_range = ReconciliationRange::new_closed(
///     (0.into(), path!("/ideas/chocolate_and_mustard"), [5; 32].into()).into(),
///     (16.into(), path!("/ideas/nectarine_satay"), [42; 32].into()).into()
/// );
///
/// let area_slice = AreaSlice::new(None, path!("/ideas"), reconciliation_range);
///
/// let in_area_but_before_slice_start = (
///     [7; 32].into(),
///     path!("/ideas"),
///     Timestamp::from(0),
/// );
///
/// let early_in_area_and_slice = (
///     [7; 32].into(),
///     path!("/ideas/nectarine_satay"),
///     Timestamp::from(0),
/// );
///
/// let late_in_area_and_slice = (
///     [41; 32].into(),
///     path!("/ideas/nectarine_satay"),
///     Timestamp::from(16),
/// );
///
/// let in_area_but_after_slice_end = (
///     [42; 32].into(),
///     path!("/ideas/nectarine_satay"),
///     Timestamp::from(16),
/// );
///
/// assert!(area.includes(&in_area_but_before_slice_start));
/// assert!(!area_slice.includes(&in_area_but_before_slice_start));
///
/// assert!(area.includes(&early_in_area_and_slice));
/// assert!(area_slice.includes(&early_in_area_and_slice));
///
/// assert!(area.includes(&late_in_area_and_slice));
/// assert!(area_slice.includes(&late_in_area_and_slice));
///
/// assert!(area.includes(&in_area_but_after_slice_end));
/// assert!(!area_slice.includes(&in_area_but_after_slice_end));
/// ```
#[derive(Debug, PartialEq, Eq, Clone, Hash)]
pub struct AreaSlice {
    subspace: Option<SubspaceId>,
    path: Path,
    reconciliation_range: ReconciliationRange,
}

impl AreaSlice {
    /// Constructs a new [`AreaSlice`] which includes [`Entries`](Entry) from either one specific [`Subspace`](SubspaceId) or arbitrary subspaces,
    /// whose [`Paths`](Path) are prefixed by the given `path`, and which fall into the given [`ReconciliationRange`].
    ///
    /// The reconciliation range of the constructed slice will be [normalised](https://willowprotocol.org/specs/grouping-entries/index.html#area_slice_range_normalised)
    /// with respect to the given subspace and path, which is to say it will be truncated to exclude entries which cannot
    /// be contained by the slice on the basis of its supspace and path alone.
    ///
    /// If this normalisation would result in an empty reconciliation range, this method panics. Use the [`AreaSlice::try_new`] method
    /// to detect and respond to such cases.
    pub fn new(
        subspace: Option<SubspaceId>,
        path: Path,
        reconciliation_range: ReconciliationRange,
    ) -> Self {
        Self::try_new(subspace, path, reconciliation_range)
            .expect("tried to construct empty AreaSlice")
    }

    /// Constructs a new [`AreaSlice`] which includes [`Entries`](Entry) from either one specific [`Subspace`](SubspaceId) or arbitrary subspaces,
    /// whose [`Paths`](Path) are prefixed by the given `path`, and which fall into the given [`ReconciliationRange`].
    ///
    /// The reconciliation range of the constructed slice will be [normalised](https://willowprotocol.org/specs/grouping-entries/index.html#area_slice_range_normalised)
    /// with respect to the given subspace and path, which is to say it will be truncated to exclude entries which cannot
    /// be contained by the slice on the basis of its supspace and path alone.
    ///
    /// This method will return an [`Err`] variant if this normalisation would result in an empty reconciliation range.
    pub fn try_new(
        subspace: Option<SubspaceId>,
        path: Path,
        reconciliation_range: ReconciliationRange,
    ) -> Result<Self, EmptyGrouping> {
        let (mut start, mut end) = reconciliation_range.into_parts();

        // When normalising a reconciliation range, the normalised range should contain exactly the valid entries contained
        // by the original range (that is, those conforming to the path and subspace constraints).
        // Consequently, the (inclusive) lower reconciliation index should increase if it must change, and the
        // (exclusive) upper reconciliation index should *also increase* to avoid excluding valid entries at the
        // upper limit of the range.

        if let Some(subspace_id) = &subspace
            && start.subspace_id() != subspace_id
        {
            // If the existing range start has a subspace beyond the allowed normalised subspace,
            // we have to jump to the next available path. Otherwise, we can just pull the
            // subspace up "within" the current path.
            if start.subspace_id() > subspace_id {
                // If this produces a path which is outside the normalisation, we will fix it
                // in the next step.
                start.1 = match start.1.try_successor() {
                    Some(p) => p,
                    // If there's no room to jump to a later path, we can jump to the
                    // earliest allowed path in the next timestamp.
                    None => {
                        let Some(timestamp) = start.0.try_successor() else {
                            return Err(EmptyGrouping);
                        };
                        start.0 = timestamp;
                        path.clone()
                    }
                }
            }
            start.2 = subspace_id.clone();
        }

        if !path.is_prefix_of(start.path()) {
            // If the range start now has a path beyond the allowed path, we have to
            // jump to the earliest allowed path in the next timestamp.
            if start.path() > &path {
                let Some(timestamp) = start.0.try_successor() else {
                    return Err(EmptyGrouping);
                };
                start.0 = timestamp
            }
            start.1 = path.clone();

            // If there is no restriction on subspaces, every subspace from the new path
            // should be included, since they were included in the range prior to normalisation.
            if subspace.is_none() {
                start.2 = SubspaceId::least();
            }
        }

        if let Some(end_index) = &mut end {
            // The logic is the same as for the end of the range: if the end of the range
            // has a higher subspace than normalisation allows, we have to jump to a later path.

            let mut normalised_range_is_open = false;

            if let Some(subspace_id) = &subspace
                && end_index.subspace_id() != subspace_id
            {
                if end_index.subspace_id() > subspace_id {
                    // If this produces a path which is outside of the normalisation, we will fix it momentarily.
                    end_index.1 = match end_index.1.try_successor() {
                        Some(p) => p,
                        // If no later path exists, we have to jump to the earliest available path
                        // of the previous timestamp.
                        None => {
                            match end_index.0.try_successor() {
                                Some(timestamp) => end_index.0 = timestamp,
                                None => normalised_range_is_open = true,
                            };
                            path.clone()
                        }
                    }
                }
                end_index.2 = subspace_id.clone();
            }

            if !path.is_prefix_of(end_index.path()) && !normalised_range_is_open {
                // If the range end now has a path before a normalised path, we have to
                // jump to the earliest available path in the following timestamp.
                if end_index.path() > &path {
                    match end_index.0.try_successor() {
                        Some(timestamp) => end_index.0 = timestamp,
                        None => normalised_range_is_open = true,
                    };
                }
                end_index.1 = path.clone();

                // If there is no restriction on subspaces, all of the subspaces up to this
                // new path were contained within the non-normalised range, and should remain so.
                // Making room *beyond* the least subspace in the new path allows new entries into
                // the range.
                if subspace.is_none() {
                    end_index.2 = SubspaceId::least();
                }
            }

            if normalised_range_is_open {
                end = None;
            }
        }

        let reconciliation_range = match end {
            None => ReconciliationRange::new_open(start),
            Some(end) => ReconciliationRange::try_new_closed(start, end)?,
        };

        Ok(Self {
            subspace,
            path,
            reconciliation_range,
        })
    }

    /// Returns the [full `AreaSlice`](https://willowprotocol.org/specs/grouping-entries/index.html#full_area_slice), which [`includes`](Grouping::includes) every [`Entry`] of a given [`Namespace`](NamespaceId).
    pub fn full() -> Self {
        AreaSlice::new(None, Path::least(), ReconciliationRange::full())
    }

    /// Returns `true` if `self` is the [full `AreaSlice`](https://willowprotocol.org/specs/grouping-entries/index.html#full_area_slice), else `false`.
    pub fn is_full(&self) -> bool {
        self.subspace.is_none() && self.path().is_empty() && self.reconciliation_range.is_full()
    }

    /// Returns the smallest [`Area`] which [`includes`](Grouping::includes) every [`Entry`] in `self`.
    pub fn enclosing_area(&self) -> Area {
        let start = self.reconciliation_range.start().timestamp();
        let times = match self.reconciliation_range.end() {
            Some(ReconciliationIndex(end, path, subspace))
                if start < *end && path.is_least() && subspace.is_least() =>
            {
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
    ///
    /// ```
    /// use willow25::prelude::*;
    ///
    /// let area_slice = AreaSlice::new(Some([17;32].into()), Path::new(), ReconciliationRange::full());
    ///
    /// assert_eq!(area_slice.subspace(), Some(&[17; 32].into()));
    /// ```
    pub fn subspace(&self) -> Option<&SubspaceId> {
        self.subspace.as_ref()
    }

    /// Returns the [`Path`] prefixing all [`Entries`](Entry) included in `self`.
    /// ```
    /// use willow25::prelude::*;
    ///
    /// let area_slice = AreaSlice::new(None, path!("/ideas"), ReconciliationRange::full());
    ///
    /// assert_eq!(area_slice.path(), &path!("/ideas"));
    /// ```
    pub fn path(&self) -> &Path {
        &self.path
    }

    /// Returns the [`ReconciliationRange`] covered by `self` within the scope of the  [`subspace`](AreaSlice::subspace_id)
    /// and [`path`](AreaSlice::path) of `self`.
    ///
    /// ```
    /// use willow25::prelude::*;
    ///
    /// let area_slice = AreaSlice::new(None, path!("/ideas"), ReconciliationRange::full());
    ///
    /// let normalised_range = ReconciliationRange::new_open(
    ///     (Timestamp::from(0), path!("/ideas"), [0;32].into()).into()
    /// );
    ///
    /// assert_eq!(area_slice.reconciliation_range(), &normalised_range);
    /// ```
    pub fn reconciliation_range(&self) -> &ReconciliationRange {
        &self.reconciliation_range
    }

    /// Returns the [`AreaSlice`] which [`includes`](Grouping::includes) exactly the [`Entries`](Entry) included by the given [`Area`].
    ///
    /// ```
    /// use willow25::prelude::*;
    ///
    /// let area = Area::new(None, Path::new(), TimeRange::new_closed(0.into(), 17.into()));
    ///
    /// let area_slice = AreaSlice::from_area(&area);
    ///
    /// let coordinates = ([5; 32].into(), path!("/ideas"), Timestamp::from(9));
    ///
    /// assert!(area_slice.includes(&coordinates));
    /// ```
    pub fn from_area(area: &Area) -> Self {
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
    ///
    /// ```
    /// use willow25::prelude::*;
    ///
    /// let area_slice = AreaSlice::from_subspace([17; 32].into());
    ///
    /// assert!(area_slice.includes(&([17; 32].into(), path!("/plans/holiday"), Timestamp::from(0))));
    /// assert_eq!(area_slice.subspace(), Some(&[17; 32].into()));
    /// ```
    pub fn from_subspace(subspace: SubspaceId) -> Self {
        Self {
            subspace: Some(subspace),
            path: Path::least(),
            reconciliation_range: ReconciliationRange::full(),
        }
    }

    /// Returns the [`AreaSlice`] which [`includes`](Grouping::includes) all [`Entries`](Entry) with a [`Path`] prefixed by the given path.
    ///
    /// ```
    /// use willow25::prelude::*;
    ///
    /// let area_slice = AreaSlice::from_path(path!("/ideas"));
    ///
    /// assert!(area_slice.includes(&([17; 32].into(), path!("/ideas/nectarine_satay"), Timestamp::from(7))));
    /// assert_eq!(area_slice.path(), &path!("/ideas"));
    /// ```
    pub fn from_path(path: Path) -> Self {
        Self {
            subspace: None,
            path,
            reconciliation_range: ReconciliationRange::full(),
        }
    }

    /// Returns the [`AreaSlice`] which includes all [`Entries`](Entry) with a [`Timestamp`] within the given [`TimeRange`].
    ///
    /// ```
    /// use willow25::prelude::*;
    ///
    /// let area_slice = AreaSlice::from_time_range(TimeRange::new_closed(1.into(), 17.into()));
    ///
    /// assert!(area_slice.includes(&([5; 32].into(), Path::new(), Timestamp::from(5))));
    /// assert!(!area_slice.includes(&([17; 32].into(), Path::new(), Timestamp::from(0))));
    /// assert!(!area_slice.includes(&([42; 32].into(), Path::new(), Timestamp::from(17))));
    /// ```
    pub fn from_time_range(times: TimeRange) -> Self {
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
        AreaSlice::full()
    }
}

impl PartialOrd for AreaSlice {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        let subspace_ordering = cmp_subspace(self.subspace.as_ref(), other.subspace.as_ref())?;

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

#[cfg(feature = "dev")]
impl<'a> Arbitrary<'a> for AreaSlice {
    fn arbitrary(u: &mut arbitrary::Unstructured<'a>) -> arbitrary::Result<Self> {
        let subspace = Option::<SubspaceId>::arbitrary(u)?;
        let path = Path::arbitrary(u)?;
        let reconciliation_range = ReconciliationRange::arbitrary(u)?;

        AreaSlice::try_new(subspace, path, reconciliation_range)
            .map_err(|_| arbitrary::Error::IncorrectFormat)
    }
}

/// Compares [`Coordinatelike`] values according to their [reconciliation order](https://willowprotocol.org/specs/grouping-entries/index.html#reconciliation_order).
///
/// Note that this comparison is not meaningful between [`Namespaced`] values (such as [`Entries`](Entry)) of differing [`NamespaceId`].
///
/// ```
/// use willow25::prelude::*;
/// use std::cmp::Ordering;
///
/// let a = ([17; 32].into(), path!("/ideas/a"), Timestamp::from(17));
/// let b = ([17; 32].into(), path!("/ideas/b"), Timestamp::from(17));
/// let c = ([16; 32].into(), path!("/ideas/b"), Timestamp::from(17));
///
/// assert_eq!(reconciliation_cmp(&a, &b), Ordering::Less);
/// assert_eq!(reconciliation_cmp(&b, &c), Ordering::Greater);
/// ```
pub fn reconciliation_cmp<C1, C2>(a: &C1, b: &C2) -> Ordering
where
    C1: Coordinatelike,
    C2: Coordinatelike,
{
    a.timestamp().cmp(&b.timestamp()).then(
        a.path()
            .cmp(b.path())
            .then(a.subspace_id().cmp(b.subspace_id())),
    )
}

/// Returns the [`ReconciliationIndex`] composed of the [`Timestamp`], [`Path`], and [`SubspaceId`] of the given coordinate.
///
/// ```
/// use willow25::prelude::*;
///
/// let coord1 = ([5; 32].into(), path!("/plans/holiday"), Timestamp::from(5));
/// let coord2 = ([17; 32].into(), path!("/ideas/chocolate_and_mustard"), Timestamp::from(5));
///
/// let index1 = reconciliation_index(&coord1);
/// let index2 = reconciliation_index(&coord2);
///
/// assert!(index1 > index2);
///
/// assert_eq!(index1.timestamp(), 5.into());
/// assert_eq!(index1.path(), &path!("/plans/holiday"));
/// assert_eq!(index1.subspace_id(), &[5; 32].into());
/// ```
pub fn reconciliation_index<C: Coordinatelike>(coord: &C) -> ReconciliationIndex {
    (
        coord.timestamp(),
        coord.path().clone(),
        coord.subspace_id().clone(),
    )
        .into()
}
