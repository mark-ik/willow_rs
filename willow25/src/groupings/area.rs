use core::ops::RangeBounds;
use core::{fmt, ops::Bound};

#[cfg(feature = "dev")]
use arbitrary::Arbitrary;

use order_theory::{GreatestElement, LeastElement, LowerSemilattice, UpperSemilattice};

use willow_data_model::prelude as wdm;

use crate::prelude::*;

wrapper! {
    /// An [`Area`](https://willowprotocol.org/specs/grouping-entries/#Area) is a box in the three-dimensional willow space, consisting of all entries matching either a single subspace id or of arbitrary subspace ids, prefixed by some [`Path`], and a [`TimeRange`](super::TimeRange).
    ///
    /// Areas are the default way by which application developers should aggregate entries. See [the specification](https://willowprotocol.org/specs/grouping-entries/#areas) for more details.
    ///
    /// ```
    /// use willow25::prelude::*;
    ///
    /// let a1 = Area::new(None, Path::new(), ..Timestamp::from(17));
    ///
    /// assert!(a1.includes(&(SubspaceId::from([5; 32]), Path::new(), Timestamp::from(9))));
    /// assert_eq!(a1.subspace(), None);
    ///
    /// let a2 = Area::new(Some(SubspaceId::from([42; 32])), Path::new(), Timestamp::from(15)..);
    /// assert_eq!(
    ///     a1.intersection(&a2),
    ///     Area::new(
    ///         Some(SubspaceId::from([42; 32])),
    ///         Path::new(),
    ///         Timestamp::from(15)..Timestamp::from(17),
    ///     ),
    /// );
    /// ```
    ///
    /// [Specification](https://willowprotocol.org/specs/grouping-entries/#Area)
    #[derive(Clone, Hash, PartialEq, Eq, PartialOrd)]
    #[cfg_attr(feature = "dev", derive(Arbitrary))]
    Area; wdm::Area<MCL, MCC, MPL, SubspaceId>
}

impl fmt::Debug for Area {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}

impl RangeBounds<SubspaceId> for Area {
    fn start_bound(&self) -> Bound<&SubspaceId> {
        match self.subspace() {
            None => Bound::Unbounded,
            Some(s) => Bound::Included(s),
        }
    }

    fn end_bound(&self) -> Bound<&SubspaceId> {
        match self.subspace() {
            None => Bound::Unbounded,
            Some(s) => Bound::Included(s),
        }
    }
}

impl RangeBounds<Timestamp> for Area {
    fn start_bound(&self) -> Bound<&Timestamp> {
        self.times().start_bound()
    }

    fn end_bound(&self) -> Bound<&Timestamp> {
        self.times().end_bound()
    }
}

impl Area {
    /// Creates a new `Area` from its constituent optional subspace id, [`Path`], and [`TimeRange`](super::TimeRange).
    ///
    /// ```
    /// use willow25::prelude::*;
    ///
    /// let a = Area::new(None, Path::new(), ..Timestamp::from(17));
    ///
    /// assert!(a.includes(&(SubspaceId::from([5; 32]), Path::new(), Timestamp::from(9))));
    /// assert_eq!(a.subspace(), None);
    /// ```
    pub fn new<TR>(subspace: Option<SubspaceId>, path: Path, times: TR) -> Self
    where
        TR: Into<TimeRange>,
    {
        wdm::Area::new(subspace, path.into(), times).into()
    }

    /// Returns a reference to the inner subspace id, if any.
    ///
    /// ```
    /// use willow25::prelude::*;
    ///
    /// let a1 = Area::new(Some(SubspaceId::from([17; 32])), Path::new(), ..Timestamp::from(17));
    /// assert_eq!(a1.subspace(), Some(&SubspaceId::from([17; 32])));
    ///
    /// let a2 = Area::new(None, Path::new(), ..Timestamp::from(17));
    /// assert_eq!(a2.subspace(), None);
    /// ```
    ///
    /// [Definition](https://willowprotocol.org/specs/grouping-entries/#AreaSubspace).
    pub fn subspace(&self) -> Option<&SubspaceId> {
        self.0.subspace()
    }

    /// Returns a reference to the inner [`Path`].
    ///
    /// ```
    /// use willow25::prelude::*;
    ///
    /// let a = Area::new(Some(SubspaceId::from([17; 32])), Path::new(), ..Timestamp::from(17));
    /// assert_eq!(a.path(), &Path::new());
    /// ```
    ///
    /// [Definition](https://willowprotocol.org/specs/grouping-entries/#AreaPath).
    pub fn path(&self) -> &Path {
        self.0.path().into()
    }

    /// Returns a reference to the inner [`TimeRange`](super::TimeRange).
    ///
    /// ```
    /// use willow25::prelude::*;
    ///
    /// let a = Area::new(Some(SubspaceId::from([17; 32])), Path::new(), ..Timestamp::from(17));
    /// assert_eq!(a.times(), &WillowRange::from(..Timestamp::from(17)));
    /// ```
    ///
    /// [Definition](https://willowprotocol.org/specs/grouping-entries/#AreaTime).
    pub fn times(&self) -> &TimeRange {
        self.0.times()
    }

    /// Sets the inner subspace id.
    pub fn set_subspace(&mut self, new_subspace: Option<SubspaceId>) {
        self.0.set_subspace(new_subspace);
    }

    /// Sets the inner [`Path`].
    pub fn set_path(&mut self, new_path: Path) {
        self.0.set_path(new_path.into());
    }

    /// Sets the inner [`TimeRange`].
    pub fn set_times<TR>(&mut self, new_range: TR)
    where
        TR: Into<TimeRange>,
    {
        self.0.set_times(new_range)
    }

    /// Returns the [subspace area](https://willowprotocol.org/specs/grouping-entries/#subspace_area) for the given subspace id, i.e., the area which includes exactly the entries of the given subspace id.
    ///
    /// ```
    /// use willow25::prelude::*;
    ///
    /// let a = Area::new_subspace(SubspaceId::from([17; 32]));
    ///
    /// assert!(a.includes(&(SubspaceId::from([17; 32]), Path::new(), Timestamp::from(9))));
    /// assert!(!a.includes(&(SubspaceId::from([18; 32]), Path::new(), Timestamp::from(9))));
    /// assert_eq!(a.subspace(), Some(&SubspaceId::from([17; 32])));
    /// ```
    pub fn new_subspace(subspace_id: SubspaceId) -> Self {
        wdm::Area::new_subspace(subspace_id).into()
    }

    /// Returns whether `self` is empty, i.e., whether it [includes](Area::includes) no values.
    ///
    /// ```
    /// use willow25::prelude::*;
    ///
    /// assert!(!Area::new(Some(SubspaceId::from([17; 32])), Path::new(), ..Timestamp::from(17)).is_empty());
    /// assert!(
    ///     Area::new(Some(SubspaceId::from([17; 32])), Path::new(), Timestamp::from(17)..Timestamp::from(17))
    ///         .is_empty()
    /// );
    /// ```
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// Returns whether an [`Entry`] of the given [coordinate](Coordinatelike) can cause [prefix pruning](https://willowprotocol.org/specs/data-model/index.html#prefix_pruning) in this area.
    ///
    /// ```
    /// use willow25::prelude::*;
    ///
    /// let a = Area::new(Some(SubspaceId::from([17; 32])), Path::new(), ..Timestamp::from(17));
    ///
    /// assert!(a.admits_pruning_by(&(SubspaceId::from([17; 32]), Path::new(), Timestamp::from(9))));
    /// assert!(!a.admits_pruning_by(&(SubspaceId::from([18; 32]), Path::new(), Timestamp::from(9))));
    /// ```
    pub fn admits_pruning_by<Coord>(&self, coord: &Coord) -> bool
    where
        Coord: Coordinatelike,
    {
        self.0.admits_pruning_by(coord)
    }

    /// Returns whether `self` [includes](https://willowprotocol.org/specs/grouping-entries/#area_include) the given [`Coordinatelike`].
    ///
    /// ```
    /// use willow25::prelude::*;
    ///
    /// let a = Area::new(Some(SubspaceId::from([17; 32])), Path::new(), ..Timestamp::from(17));
    ///
    /// assert!(a.includes(&(SubspaceId::from([17; 32]), Path::new(), Timestamp::from(9))));
    /// assert!(!a.includes(&(SubspaceId::from([18; 32]), Path::new(), Timestamp::from(9))));
    /// ```
    #[doc(alias = "contains")]
    pub fn includes<Coord>(&self, coord: &Coord) -> bool
    where
        Coord: Coordinatelike,
    {
        self.0.includes(coord)
    }

    /// Returns whether the [`intersection`](Area::intersection) of `self` and `other` [includes](Area::includes) the given value.
    ///
    /// More efficient than actually creating the intersection and then calling [`includes`](Area::includes).
    ///
    /// ```
    /// use willow25::prelude::*;
    ///
    /// let a1 = Area::new(Some(SubspaceId::from([17; 32])), Path::new(), ..Timestamp::from(17));
    /// let a2 = Area::new(Some(SubspaceId::from([17; 32])), Path::new(), ..Timestamp::from(15));
    ///
    /// assert!(a1.does_intersection_include_value(
    ///     &a2,
    ///     &(SubspaceId::from([17; 32]), Path::new(), Timestamp::from(9)),
    /// ));
    /// assert!(!a1.does_intersection_include_value(
    ///     &a2,
    ///     &(SubspaceId::from([17; 32]), Path::new(), Timestamp::from(16)),
    /// ));
    /// assert!(!a1.does_intersection_include_value(
    ///     &a2,
    ///     &(SubspaceId::from([17; 32]), Path::new(), Timestamp::from(19)),
    /// ));
    /// ```
    pub fn does_intersection_include_value<Coord>(&self, other: &Self, coord: &Coord) -> bool
    where
        Coord: Coordinatelike,
    {
        self.0.does_intersection_include_value(other.into(), coord)
    }

    /// Returns whether every possible item that is [included](Area::includes) in `other` is also [Area](Range3d::includes) in `self`.
    ///
    /// This method is equivalent to checking whether `self >= other`.
    ///
    /// ```
    /// use willow25::prelude::*;
    ///
    /// let a1 = Area::new(Some(SubspaceId::from([17; 32])), Path::new(), ..Timestamp::from(17));
    /// let a2 = Area::new(Some(SubspaceId::from([17; 32])), Path::new(), ..Timestamp::from(15));
    /// let a3 = Area::new(Some(SubspaceId::from([17; 32])), Path::new(), Timestamp::from(15)..);
    ///
    /// assert!(a1.includes_area(&a1));
    /// assert!(a1.includes_area(&a2));
    /// assert!(!a1.includes_area(&a3));
    /// ```
    #[doc(alias = "contains_area")]
    pub fn includes_area(&self, other: &Self) -> bool {
        self.0.includes_area(other.into())
    }

    /// Returns whether every possible item that is [included](Range3d::includes) in `other` is also [included](Range3d::includes) in `self` and there exists at least one item [included](Range3d::includes) in `self` but not [included](Range3d::includes) in `other`.
    ///
    /// This method is equivalent to checking whether `self > other`.
    ///
    /// ```
    /// use willow25::prelude::*;
    ///
    /// let a1 = Area::new(Some(SubspaceId::from([17; 32])), Path::new(), ..Timestamp::from(17));
    /// let a2 = Area::new(Some(SubspaceId::from([17; 32])), Path::new(), ..Timestamp::from(15));
    /// let a3 = Area::new(Some(SubspaceId::from([17; 32])), Path::new(), Timestamp::from(15)..);
    ///
    /// assert!(!a1.strictly_includes_area(&a1));
    /// assert!(a1.strictly_includes_area(&a2));
    /// assert!(!a1.strictly_includes_area(&a3));
    /// ```
    #[doc(alias = "strictly_contains_area")]
    pub fn strictly_includes_area(&self, other: &Self) -> bool {
        self.0.strictly_includes_area(other.into())
    }

    /// Returns the intersection of `self` and `other`, i.e., the [`Area`] which [includes](Area::includes) exactly those values [included](Area::includes) in both `self` and `other`.
    ///
    /// This method is equivalent to [`Area::greatest_lower_bound`].
    ///
    /// If you want to check whether some value is [included](Area::includes) in the intersecion of two areas, prefer [`Area::does_intersection_include_value`] over explicitly constructing the intersection.
    ///
    /// ```
    /// use willow25::prelude::*;
    ///
    /// let a1 = Area::new(Some(SubspaceId::from([17; 32])), Path::new(), ..Timestamp::from(17));
    /// let a2 = Area::new(None, Path::new(), Timestamp::from(15)..);
    ///
    /// assert_eq!(
    ///     a1.intersection(&a2),
    ///     Area::new(Some(SubspaceId::from([17; 32])), Path::new(), Timestamp::from(15)..Timestamp::from(17)),
    /// );
    /// ```
    #[doc(alias("intersect", "greatest_lower_bound", "glb", "meet"))]
    pub fn intersection(&self, other: &Self) -> Self {
        self.0.intersection(other.into()).into()
    }

    /// Returns the `Area` which [includes](Area::includes) every [coordinate](Coordinatelike).
    ///
    /// ```
    /// use willow25::prelude::*;
    ///
    /// let a = Area::full();
    ///
    /// assert!(a.includes(&(SubspaceId::from([5; 32]), Path::new(), Timestamp::from(9))));
    /// assert!(a.includes(&(SubspaceId::from([16; 32]), Path::new(), Timestamp::from(9))));
    /// ```
    pub fn full() -> Self {
        wdm::Area::full().into()
    }

    /// Returns whether `self` is the full area, i.e., the area which [includes](Area::includes) every [coordinate](Coordinatelike).
    ///
    /// ```
    /// use willow25::prelude::*;
    ///
    /// assert!(Area::full().is_full());
    /// assert!(!Area::new(Some(SubspaceId::from([17; 32])), Path::new(), ..Timestamp::from(17)).is_full());
    /// ```
    pub fn is_full(&self) -> bool {
        self.0.is_full()
    }

    /// Returns an empty area.
    ///
    /// ```
    /// use willow25::prelude::*;
    ///
    /// assert!(Area::empty().is_empty());
    /// ```
    pub fn empty() -> Self {
        wdm::Area::empty().into()
    }
}

impl LeastElement for Area {
    fn least() -> Self {
        wdm::Area::least().into()
    }
}

impl GreatestElement for Area {
    fn greatest() -> Self {
        wdm::Area::greatest().into()
    }
}

impl LowerSemilattice for Area {
    fn greatest_lower_bound(&self, other: &Self) -> Self {
        self.0.greatest_lower_bound(other.into()).into()
    }
}

impl UpperSemilattice for Area {
    fn least_upper_bound(&self, other: &Self) -> Self {
        self.0.least_upper_bound(other.into()).into()
    }
}
