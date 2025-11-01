use core::cmp::Ordering;
use core::fmt::Debug;

#[cfg(feature = "dev")]
use arbitrary::Arbitrary;

use order_theory::{
    GreatestElement, LeastElement, LowerSemilattice, PredecessorExceptForLeast,
    SuccessorExceptForGreatest, UpperSemilattice,
};

use crate::prelude::*;

/// An [`Area`](https://willowprotocol.org/specs/grouping-entries/#Area) is a box in the three-dimensional willow space, consisting of all entries matching either a single subspace id or of arbitrary subspace ids, prefixed by some [`Path`], and a [`TimeRange`](super::TimeRange).
///
/// Areas are the default way by which application developers should aggregate entries. See [the specification](https://willowprotocol.org/specs/grouping-entries/#areas) for more details.
///
/// ```
/// use willow_data_model::prelude::*;
///
/// let a1 = Area::<2, 2, 2, u8>::new(None, Path::new(), ..Timestamp::from(17));
///
/// assert!(a1.includes(&(6, Path::new(), Timestamp::from(9))));
/// assert_eq!(a1.subspace(), None);
///
/// let a2 = Area::<2, 2, 2, u8>::new(Some(42), Path::new(), Timestamp::from(15)..);
/// assert_eq!(
///     a1.intersection(&a2),
///     Area::<2, 2, 2, u8>::new(
///         Some(42),
///         Path::new(),
///         Timestamp::from(15)..Timestamp::from(17),
///     ),
/// );
/// ```
///
/// [Specification](https://willowprotocol.org/specs/grouping-entries/#Area)
#[derive(Clone, Hash, Debug)]
#[cfg_attr(feature = "dev", derive(Arbitrary))]
pub struct Area<const MCL: usize, const MCC: usize, const MPL: usize, S> {
    subspace: Option<S>,
    path: Path<MCL, MCC, MPL>,
    times: TimeRange,
}

impl<const MCL: usize, const MCC: usize, const MPL: usize, S> Area<MCL, MCC, MPL, S> {
    /// Creates a new `Area` from its constituent optional subspace id, [`Path`], and [`TimeRange`](super::TimeRange).
    ///
    /// ```
    /// use willow_data_model::prelude::*;
    ///
    /// let a = Area::<2, 2, 2, u8>::new(None, Path::new(), ..Timestamp::from(17));
    ///
    /// assert!(a.includes(&(6, Path::new(), Timestamp::from(9))));
    /// assert_eq!(a.subspace(), None);
    /// ```
    pub fn new<TR>(subspace: Option<S>, path: Path<MCL, MCC, MPL>, times: TR) -> Self
    where
        TR: Into<TimeRange>,
    {
        Self {
            subspace,
            path,
            times: times.into(),
        }
    }

    /// Returns a reference to the inner subspace id, if any.
    ///
    /// ```
    /// use willow_data_model::prelude::*;
    ///
    /// let a1 = Area::<2, 2, 2, u8>::new(Some(17), Path::new(), ..Timestamp::from(17));
    /// assert_eq!(a1.subspace(), Some(&17));
    ///
    /// let a2 = Area::<2, 2, 2, u8>::new(None, Path::new(), ..Timestamp::from(17));
    /// assert_eq!(a2.subspace(), None);
    /// ```
    ///
    /// [Definition](https://willowprotocol.org/specs/grouping-entries/#AreaSubspace).
    pub fn subspace(&self) -> Option<&S> {
        self.subspace.as_ref()
    }

    /// Returns a reference to the inner [`Path`].
    ///
    /// ```
    /// use willow_data_model::prelude::*;
    ///
    /// let a = Area::<2, 2, 2, u8>::new(Some(17), Path::new(), ..Timestamp::from(17));
    /// assert_eq!(a.path(), &Path::new());
    /// ```
    ///
    /// [Definition](https://willowprotocol.org/specs/grouping-entries/#AreaPath).
    pub fn path(&self) -> &Path<MCL, MCC, MPL> {
        &self.path
    }

    /// Returns a reference to the inner [`TimeRange`](super::TimeRange).
    ///
    /// ```
    /// use willow_data_model::prelude::*;
    ///
    /// let a = Area::<2, 2, 2, u8>::new(Some(17), Path::new(), ..Timestamp::from(17));
    /// assert_eq!(a.times(), &WillowRange::from(..Timestamp::from(17)));
    /// ```
    ///
    /// [Definition](https://willowprotocol.org/specs/grouping-entries/#AreaTime).
    pub fn times(&self) -> &TimeRange {
        &self.times
    }

    /// Sets the inner subspace id.
    pub fn set_subspace(&mut self, new_subspace_id: Option<S>) {
        self.subspace = new_subspace_id;
    }

    /// Sets the inner [`Path`].
    pub fn set_path(&mut self, new_path: Path<MCL, MCC, MPL>) {
        self.path = new_path;
    }

    /// Sets the inner [`SubspaceRange`](super::SubspaceRange).
    pub fn set_times<TR>(&mut self, new_range: TR)
    where
        TR: Into<TimeRange>,
    {
        self.times = new_range.into();
    }

    /// Returns the [subspace area](https://willowprotocol.org/specs/grouping-entries/#subspace_area) for the given subspace id, i.e., the area which includes exactly the entries of the given subspace id.
    ///
    /// ```
    /// use willow_data_model::prelude::*;
    ///
    /// let a = Area::<2, 2, 2, u8>::new_subspace(17);
    ///
    /// assert!(a.includes(&(17, Path::new(), Timestamp::from(9))));
    /// assert!(!a.includes(&(18, Path::new(), Timestamp::from(9))));
    /// assert_eq!(a.subspace(), Some(&17));
    /// ```
    pub fn new_subspace(subspace_id: S) -> Self {
        Self::new(Some(subspace_id), Path::new(), ..)
    }
}

impl<const MCL: usize, const MCC: usize, const MPL: usize, S> Area<MCL, MCC, MPL, S>
where
    S: Ord + PredecessorExceptForLeast + SuccessorExceptForGreatest,
{
    /// Returns whether `self` is empty, i.e., whether it [includes](Area::includes) no values.
    ///
    /// ```
    /// use willow_data_model::prelude::*;
    ///
    /// assert!(!Area::<2, 2, 2, u8>::new(Some(17), Path::new(), ..Timestamp::from(17)).is_empty());
    /// assert!(
    ///     Area::<2, 2, 2, u8>::new(Some(17), Path::new(), Timestamp::from(17)..Timestamp::from(17))
    ///         .is_empty()
    /// );
    /// ```
    pub fn is_empty(&self) -> bool {
        self.times().is_empty()
    }

    /// Returns whether an [`Entry`] of the given [coordinate](Coordinatelike) can cause [prefix pruning](https://willowprotocol.org/specs/data-model/index.html#prefix_pruning) in this area.
    ///
    /// ```
    /// use willow_data_model::prelude::*;
    ///
    /// let a = Area::<2, 2, 2, u8>::new(Some(17), Path::new(), ..Timestamp::from(17));
    ///
    /// assert!(a.admits_pruning_by(&(17, Path::new(), Timestamp::from(9))));
    /// assert!(!a.admits_pruning_by(&(18, Path::new(), Timestamp::from(9))));
    /// ```
    pub fn admits_pruning_by<Coord>(&self, coord: &Coord) -> bool
    where
        Coord: Coordinatelike<MCL, MCC, MPL, S>,
    {
        if let Some(s) = self.subspace() {
            if s != coord.wdm_subspace_id() {
                return false;
            }
        }

        if coord.wdm_timestamp() < *self.times().start() {
            return false;
        }

        coord.wdm_path().is_related_to(self.path())
    }
}

impl<const MCL: usize, const MCC: usize, const MPL: usize, S> Area<MCL, MCC, MPL, S>
where
    S: Clone + Ord + PredecessorExceptForLeast + SuccessorExceptForGreatest,
{
    /// Returns whether `self` [includes](https://willowprotocol.org/specs/grouping-entries/#area_include) the given [`Coordinatelike`].
    ///
    /// ```
    /// use willow_data_model::prelude::*;
    ///
    /// let a = Area::<2, 2, 2, u8>::new(Some(17), Path::new(), ..Timestamp::from(17));
    ///
    /// assert!(a.includes(&(17, Path::new(), Timestamp::from(9))));
    /// assert!(!a.includes(&(18, Path::new(), Timestamp::from(9))));
    /// ```
    #[doc(alias = "contains")]
    pub fn includes<Coord>(&self, coord: &Coord) -> bool
    where
        Coord: Coordinatelike<MCL, MCC, MPL, S>,
    {
        coord.wdm_is_included_in_time_range(self.times())
            && self
                .subspace()
                .map(|subspace_id| subspace_id == coord.wdm_subspace_id())
                .unwrap_or(true)
            && coord.wdm_path().is_prefixed_by(self.path())
    }

    /// Returns whether the [`intersection`](Area::intersection) of `self` and `other` [includes](Area::includes) the given value.
    ///
    /// More efficient than actually creating the intersection and then calling [`includes`](Area::includes).
    ///
    /// ```
    /// use willow_data_model::prelude::*;
    ///
    /// let a1 = Area::<2, 2, 2, u8>::new(Some(17), Path::new(), ..Timestamp::from(17));
    /// let a2 = Area::<2, 2, 2, u8>::new(Some(17), Path::new(), ..Timestamp::from(15));
    ///
    /// assert!(a1.does_intersection_include_value(&a2, &(17, Path::new(), Timestamp::from(9))));
    /// assert!(!a1.does_intersection_include_value(&a2, &(17, Path::new(), Timestamp::from(16))));
    /// assert!(!a1.does_intersection_include_value(&a2, &(17, Path::new(), Timestamp::from(19))));
    /// ```
    pub fn does_intersection_include_value<Coord>(&self, other: &Self, coord: &Coord) -> bool
    where
        Coord: Coordinatelike<MCL, MCC, MPL, S>,
    {
        self.includes(coord) && other.includes(coord)
    }

    /// Returns whether every possible item that is [included](Area::includes) in `other` is also [Area](Range3d::includes) in `self`.
    ///
    /// This method is equivalent to checking whether `self >= other`.
    ///
    /// ```
    /// use willow_data_model::prelude::*;
    ///
    /// let a1 = Area::<2, 2, 2, u8>::new(Some(17), Path::new(), ..Timestamp::from(17));
    /// let a2 = Area::<2, 2, 2, u8>::new(Some(17), Path::new(), ..Timestamp::from(15));
    /// let a3 = Area::<2, 2, 2, u8>::new(Some(17), Path::new(), Timestamp::from(15)..);
    ///
    /// assert!(a1.includes_area(&a1));
    /// assert!(a1.includes_area(&a2));
    /// assert!(!a1.includes_area(&a3));
    /// ```
    #[doc(alias = "contains_area")]
    pub fn includes_area(&self, other: &Self) -> bool {
        self >= other
    }

    /// Returns whether every possible item that is [included](Range3d::includes) in `other` is also [included](Range3d::includes) in `self` and there exists at least one item [included](Range3d::includes) in `self` but not [included](Range3d::includes) in `other`.
    ///
    /// This method is equivalent to checking whether `self > other`.
    ///
    /// ```
    /// use willow_data_model::prelude::*;
    ///
    /// let a1 = Area::<2, 2, 2, u8>::new(Some(17), Path::new(), ..Timestamp::from(17));
    /// let a2 = Area::<2, 2, 2, u8>::new(Some(17), Path::new(), ..Timestamp::from(15));
    /// let a3 = Area::<2, 2, 2, u8>::new(Some(17), Path::new(), Timestamp::from(15)..);
    ///
    /// assert!(!a1.strictly_includes_area(&a1));
    /// assert!(a1.strictly_includes_area(&a2));
    /// assert!(!a1.strictly_includes_area(&a3));
    /// ```
    #[doc(alias = "strictly_contains_area")]
    pub fn strictly_includes_area(&self, other: &Self) -> bool {
        self > other
    }

    /// Returns the intersection of `self` and `other`, i.e., the [`Area`] which [includes](Area::includes) exactly those values [included](Area::includes) in both `self` and `other`.
    ///
    /// This method is equivalent to [`Area::greatest_lower_bound`].
    ///
    /// If you want to check whether some value is [included](Area::includes) in the intersecion of two areas, prefer [`Area::does_intersection_include_value`] over explicitly constructing the intersection.
    ///
    /// ```
    /// use willow_data_model::prelude::*;
    ///
    /// let a1 = Area::<2, 2, 2, u8>::new(Some(17), Path::new(), ..Timestamp::from(17));
    /// let a2 = Area::<2, 2, 2, u8>::new(None, Path::new(), Timestamp::from(15)..);
    ///
    /// assert_eq!(
    ///     a1.intersection(&a2),
    ///     Area::<2, 2, 2, u8>::new(Some(17), Path::new(), Timestamp::from(15)..Timestamp::from(17)),
    /// );
    /// ```
    #[doc(alias("intersect", "greatest_lower_bound", "glb", "meet"))]
    pub fn intersection(&self, other: &Self) -> Self {
        self.greatest_lower_bound(other)
    }
}

/// An area is equal to another iff both include exactly the same values.
///
/// This implementation assumes that `S` is inhabited by more than one value.
impl<const MCL: usize, const MCC: usize, const MPL: usize, S> PartialEq<Self>
    for Area<MCL, MCC, MPL, S>
where
    S: Clone + Ord + PredecessorExceptForLeast + SuccessorExceptForGreatest,
{
    fn eq(&self, other: &Self) -> bool {
        match (self.is_empty(), other.is_empty()) {
            (true, true) => true,
            (true, false) | (false, true) => false,
            (false, false) => {
                self.subspace() == other.subspace()
                    && self.path() == other.path()
                    && self.times() == other.times()
            }
        }
    }
}

impl<const MCL: usize, const MCC: usize, const MPL: usize, S> Eq for Area<MCL, MCC, MPL, S> where
    S: Clone + Ord + PredecessorExceptForLeast + SuccessorExceptForGreatest
{
}

/// An area is less than another iff all values included in the first are also included in the other.
///
/// This implementation assumes that `S` is inhabited by more than one value.
impl<const MCL: usize, const MCC: usize, const MPL: usize, S> PartialOrd<Self>
    for Area<MCL, MCC, MPL, S>
where
    S: Clone + Ord + PredecessorExceptForLeast + SuccessorExceptForGreatest,
{
    /// A 3d-range is less than another iff all values included in the first are also included in the other.
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        match (self.is_empty(), other.is_empty()) {
            (true, true) => Some(Ordering::Equal),
            (true, false) => Some(Ordering::Less),
            (false, true) => Some(Ordering::Greater),
            (false, false) => {
                match (
                    cmp_subspace(self.subspace(), other.subspace())?,
                    other.path().prefix_cmp(self.path())?,
                    self.times().partial_cmp(other.times())?,
                ) {
                    (Ordering::Equal, Ordering::Equal, Ordering::Equal) => Some(Ordering::Equal),
                    (subspaces_cmp, paths_cmp, times_cmp) => {
                        if subspaces_cmp.is_le() && paths_cmp.is_le() && times_cmp.is_le() {
                            Some(Ordering::Less)
                        } else if subspaces_cmp.is_ge() && paths_cmp.is_ge() && times_cmp.is_ge() {
                            Some(Ordering::Greater)
                        } else {
                            None
                        }
                    }
                }
            }
        }
    }
}

impl<const MCL: usize, const MCC: usize, const MPL: usize, S> Area<MCL, MCC, MPL, S>
where
    S: LeastElement,
{
    /// Returns the `Area` which [includes](Area::includes) every [coordinate](Coordinatelike).
    ///
    /// ```
    /// use willow_data_model::prelude::*;
    ///
    /// let a = Area::<2, 2, 2, u8>::full();
    ///
    /// assert!(a.includes(&(6, Path::new(), Timestamp::from(9))));
    /// assert!(a.includes(&(16, Path::new(), Timestamp::from(9))));
    /// ```
    pub fn full() -> Self {
        Self::new(None, Path::new(), TimeRange::full())
    }

    /// Returns whether `self` is the full area, i.e., the area which [includes](Area::includes) every [coordinate](Coordinatelike).
    ///
    /// ```
    /// use willow_data_model::prelude::*;
    ///
    /// assert!(Area::<2, 2, 2, u8>::full().is_full());
    /// assert!(!Area::<2, 2, 2, u8>::new(Some(17), Path::new(), ..Timestamp::from(17)).is_full());
    /// ```
    pub fn is_full(&self) -> bool {
        self.subspace().is_none() && self.times().is_full() && self.path().is_empty()
    }
}

impl<const MCL: usize, const MCC: usize, const MPL: usize, S> Area<MCL, MCC, MPL, S>
where
    S: Clone + Ord + PredecessorExceptForLeast + SuccessorExceptForGreatest,
{
    /// Returns an empty area.
    ///
    /// ```
    /// use willow_data_model::prelude::*;
    ///
    /// assert!(Area::<2, 2, 2, u8>::empty().is_empty());
    /// ```
    pub fn empty() -> Self {
        Self::least()
    }
}

impl<const MCL: usize, const MCC: usize, const MPL: usize, S> LeastElement
    for Area<MCL, MCC, MPL, S>
where
    S: Clone + Ord + PredecessorExceptForLeast + SuccessorExceptForGreatest,
{
    fn least() -> Self {
        Self::new(None, Path::new(), TimeRange::least())
    }
}

impl<const MCL: usize, const MCC: usize, const MPL: usize, S> GreatestElement
    for Area<MCL, MCC, MPL, S>
where
    S: Clone + Ord + PredecessorExceptForLeast + SuccessorExceptForGreatest,
{
    fn greatest() -> Self {
        Self::full()
    }
}

impl<const MCL: usize, const MCC: usize, const MPL: usize, S> LowerSemilattice
    for Area<MCL, MCC, MPL, S>
where
    S: Clone + Ord + PredecessorExceptForLeast + SuccessorExceptForGreatest,
{
    fn greatest_lower_bound(&self, other: &Self) -> Self {
        let subspace = match (self.subspace(), other.subspace()) {
            (None, None) => None,
            (Some(s), None) | (None, Some(s)) => Some(s.clone()),
            (Some(s1), Some(s2)) => {
                if s1 == s2 {
                    Some(s1.clone())
                } else {
                    return Self::least();
                }
            }
        };

        let path = match self.path().prefix_cmp(other.path()) {
            Some(Ordering::Greater) | Some(Ordering::Equal) => self.path().clone(),
            Some(Ordering::Less) => other.path().clone(),
            None => return Self::least(),
        };

        Self::new(
            subspace,
            path,
            self.times().greatest_lower_bound(other.times()),
        )
    }
}

impl<const MCL: usize, const MCC: usize, const MPL: usize, S> UpperSemilattice
    for Area<MCL, MCC, MPL, S>
where
    S: Clone + Ord + PredecessorExceptForLeast + SuccessorExceptForGreatest,
{
    fn least_upper_bound(&self, other: &Self) -> Self {
        if self.is_empty() {
            other.clone()
        } else if other.is_empty() {
            self.clone()
        } else {
            let subspace = match (self.subspace(), other.subspace()) {
                (None, None) => None,
                (Some(_), None) | (None, Some(_)) => None,
                (Some(s1), Some(s2)) => {
                    if s1 == s2 {
                        Some(s1.clone())
                    } else {
                        None
                    }
                }
            };

            let path = self.path().longest_common_prefix(other.path());

            Self::new(
                subspace,
                path,
                self.times().least_upper_bound(other.times()),
            )
        }
    }
}

fn cmp_subspace<S: PartialEq>(s1: Option<&S>, s2: Option<&S>) -> Option<Ordering> {
    match (s1, s2) {
        (None, None) => Some(Ordering::Equal),
        (Some(_), None) => Some(Ordering::Less),
        (None, Some(_)) => Some(Ordering::Greater),
        (Some(s1), Some(s2)) => {
            if s1 == s2 {
                Some(Ordering::Equal)
            } else {
                return None;
            }
        }
    }
}
