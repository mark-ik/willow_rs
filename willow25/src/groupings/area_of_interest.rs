use core::{cmp::Ordering, fmt};

#[cfg(feature = "dev")]
use arbitrary::Arbitrary;

use order_theory::{GreatestElement, LeastElement, LowerSemilattice, UpperSemilattice};

use willow_data_model::prelude as wdm;

use crate::prelude::*;

wrapper! {
    /// An [`AreaOfInterest`](https://willowprotocol.org/specs/grouping-entries/#Area) is an [`Area`] together with a maximum number of entries it may include, and a maximum sum of total [payload_lengths](https://willowprotocol.org/specs/data-model/index.html#entry_payload_length) for the included entries.
    ///
    /// A [`max_count`](https://willowprotocol.org/specs/grouping-entries/#aoi_count) of [`u64::MAX`] indicates that there is no limit on the number of entries. A [`max_size`](https://willowprotocol.org/specs/grouping-entries/#aoi_size) of [`u64::MAX`] indicates that there is no limit on the total [payload_lengths](https://willowprotocol.org/specs/data-model/index.html#entry_payload_length) of the entries.
    ///
    /// ```
    /// use willow25::prelude::*;
    ///
    /// let aoi = AreaOfInterest::new(Area::new(None, Path::new(), ..Timestamp::from(17)), 5, 400);
    ///
    /// assert_eq!(aoi.area(), &Area::new(None, Path::new(), ..Timestamp::from(17)));
    /// assert_eq!(aoi.max_count(), 5);
    /// assert_eq!(aoi.max_size(), 400);
    /// ```
    ///
    /// [Specification](https://willowprotocol.org/specs/grouping-entries/#aois)
    #[derive(Clone, Hash, PartialEq, Eq, PartialOrd)]
    #[cfg_attr(feature = "dev", derive(Arbitrary))]
    AreaOfInterest; wdm::AreaOfInterest<MCL, MCC, MPL, SubspaceId>
}

impl fmt::Debug for AreaOfInterest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}

impl AreaOfInterest {
    /// Creates a new `AreaOfInterest` from its constituent [`Area`], [max_count](https://willowprotocol.org/specs/grouping-entries/#aoi_count), and [max_size](https://willowprotocol.org/specs/grouping-entries/#aoi_size).
    ///
    /// A [`max_count`](https://willowprotocol.org/specs/grouping-entries/#aoi_count) of [`u64::MAX`] indicates that there is no limit on the number of entries. A [`max_size`](https://willowprotocol.org/specs/grouping-entries/#aoi_size) of [`u64::MAX`] indicates that there is no limit on the total [payload_lengths](https://willowprotocol.org/specs/data-model/index.html#entry_payload_length) of the entries.
    ///
    /// ```
    /// use willow25::prelude::*;
    ///
    /// let aoi = AreaOfInterest::new(Area::new(None, Path::new(), ..Timestamp::from(17)), 5, 400);
    ///
    /// assert_eq!(aoi.area(), &Area::new(None, Path::new(), ..Timestamp::from(17)));
    /// assert_eq!(aoi.max_count(), 5);
    /// assert_eq!(aoi.max_size(), 400);
    /// ```
    pub fn new(area: Area, max_count: u64, max_size: u64) -> Self {
        wdm::AreaOfInterest::<MCL, MCC, MPL, SubspaceId>::new(area.into(), max_count, max_size)
            .into()
    }

    /// Returns a reference to the inner [`Area`].
    ///
    /// ```
    /// use willow25::prelude::*;
    ///
    /// let aoi = AreaOfInterest::new(Area::new(None, Path::new(), ..Timestamp::from(17)), 5, 400);    ///
    /// assert_eq!(aoi.area(), &Area::new(None, Path::new(), ..Timestamp::from(17)));
    /// ```
    ///
    /// [Definition](https://willowprotocol.org/specs/grouping-entries/#aoi_area).
    pub fn area(&self) -> &Area {
        self.0.area().into()
    }

    /// Returns the [max_count](https://willowprotocol.org/specs/grouping-entries/#aoi_count) of entries.
    ///
    /// A [`max_count`](https://willowprotocol.org/specs/grouping-entries/#aoi_count) of [`u64::MAX`] indicates that there is no limit on the number of entries in this area of interest.
    ///
    /// ```
    /// use willow25::prelude::*;
    ///
    /// let aoi = AreaOfInterest::new(Area::new(None, Path::new(), ..Timestamp::from(17)), 5, 400);
    /// assert_eq!(aoi.max_count(), 5);
    /// ```
    ///
    /// [Definition](https://willowprotocol.org/specs/grouping-entries/#AreaPath).
    pub fn max_count(&self) -> u64 {
        self.0.max_count()
    }

    /// Returns the [max_count](https://willowprotocol.org/specs/grouping-entries/#aoi_count) of entries.
    ///
    /// A [`max_size`](https://willowprotocol.org/specs/grouping-entries/#aoi_size) of [`u64::MAX`] indicates that there is no limit on the total [payload_lengths](https://willowprotocol.org/specs/data-model/index.html#entry_payload_length) of the entries in this area of interest.
    ///
    /// ```
    /// use willow25::prelude::*;
    ///
    /// let aoi = AreaOfInterest::new(Area::new(None, Path::new(), ..Timestamp::from(17)), 5, 400);
    /// assert_eq!(aoi.max_size(), 400);
    /// ```
    ///
    /// [Definition](https://willowprotocol.org/specs/grouping-entries/#AreaPath).
    pub fn max_size(&self) -> u64 {
        self.0.max_size()
    }

    /// Sets the inner area.
    pub fn set_area(&mut self, new_area: Area) {
        self.0.set_area(new_area.into())
    }

    /// Sets the [`max_count`](https://willowprotocol.org/specs/grouping-entries/#aoi_count).
    ///
    /// A [`max_count`](https://willowprotocol.org/specs/grouping-entries/#aoi_count) of [`u64::MAX`] indicates that there is no limit on the number of entries in this area of interest.
    pub fn set_max_count(&mut self, new_max_count: u64) {
        self.0.set_max_count(new_max_count);
    }

    /// Sets the [`max_size`](https://willowprotocol.org/specs/grouping-entries/#aoi_size).
    ///
    /// A [`max_size`](https://willowprotocol.org/specs/grouping-entries/#aoi_size) of [`u64::MAX`] indicates that there is no limit on the total [payload_lengths](https://willowprotocol.org/specs/data-model/index.html#entry_payload_length) of the entries in this area of interest.
    pub fn set_max_size(&mut self, new_max_size: u64) {
        self.0.set_max_size(new_max_size);
    }

    /// Implements an unspecified total order on `Self`. This ordering does not reflect any semantic properties of the Willow data model; it is intended for usage in data structures which require totally order values to work.
    pub fn nonsemantic_cmp(&self, other: &Self) -> Ordering {
        self.0.nonsemantic_cmp(&other.0)
    }

    /// Implements an unspecified partial order on `Self`, which is compatible with the total ordering of `nonsemantic_cmp`.
    pub fn nonsemantic_partial_cmp(&self, other: &Self) -> Option<Ordering> {
        self.0.nonsemantic_partial_cmp(&other.0)
    }

    /// Implements an unspecified equality relation on `Self`, which is compatible with the total ordering of `nonsemantic_cmp`.
    pub fn nonsemantic_eq(&self, other: &Self) -> bool {
        self.0.nonsemantic_eq(&other.0)
    }

    /// Hashes `self` in a way compatible with [`self.nonsemantic_cmp`](AreaOfInterest::nonsemantic_cmp): if two values compare as equal with that function, they have the same hash. Values which compare as equal according to the [`PartialEq`] impl of `Self` are allowed to have different hashes however, if they do not compare as equal according to `nonsemantic_cmp`.
    pub fn nonsemantic_hash<H>(&self, state: &mut H)
    where
        H: core::hash::Hasher,
    {
        self.0.nonsemantic_hash(state);
    }
}

impl AreaOfInterest {
    /// Returns `true` iff this area of interest cannot possibly contain any entries.
    ///
    /// ```
    /// use willow25::prelude::*;
    ///
    /// assert!(
    ///     !AreaOfInterest::new(
    ///         Area::new(None, Path::new(), ..Timestamp::from(17)),
    ///         5,
    ///         400,
    ///     ).is_empty(),
    /// );
    /// assert!(
    ///     !AreaOfInterest::new(
    ///         Area::new(None, Path::new(), ..Timestamp::from(17)),
    ///         5,
    ///         0, // Could still possibly contain entries with a payload_length of zero.
    ///     ).is_empty(),
    /// );
    ///
    /// assert!(
    ///     AreaOfInterest::new(
    ///         Area::new(None, Path::new(), ..Timestamp::from(17)),
    ///         0,
    ///         400,
    ///     ).is_empty(),
    /// );
    /// assert!(
    ///     AreaOfInterest::new(
    ///         Area::empty(),
    ///         5,
    ///         400,
    ///     ).is_empty(),
    /// );
    /// ```
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// Returns the [intersection](https://willowprotocol.org/specs/grouping-entries/#aoi_intersection) of `self` and `other`.
    ///
    /// ```
    /// use willow25::prelude::*;
    ///
    /// let aoi1 = AreaOfInterest::new(
    ///     Area::new(None, Path::new(), ..Timestamp::from(17)),
    ///     5,
    ///     400,
    /// );
    /// let aoi2 = AreaOfInterest::new(
    ///     Area::new(None, Path::new(), Timestamp::from(14)..),
    ///     12,
    ///     32,
    /// );
    ///
    /// assert_eq!(
    ///     aoi1.intersection(&aoi2),
    ///     AreaOfInterest::new(
    ///         Area::new(
    ///             None,
    ///             Path::new(),
    ///             Timestamp::from(14)..Timestamp::from(17),
    ///         ),
    ///         5,
    ///         32,
    ///     ),
    /// );
    /// ```
    pub fn intersection(&self, other: &Self) -> Self {
        self.0.intersection(other.into()).into()
    }
}

impl LeastElement for AreaOfInterest {
    fn least() -> Self {
        wdm::AreaOfInterest::<MCL, MCC, MPL, SubspaceId>::least().into()
    }

    fn is_least(&self) -> bool {
        self.0.is_least()
    }
}

impl GreatestElement for AreaOfInterest {
    fn greatest() -> Self {
        wdm::AreaOfInterest::<MCL, MCC, MPL, SubspaceId>::greatest().into()
    }

    fn is_greatest(&self) -> bool {
        self.0.is_greatest()
    }
}

impl LowerSemilattice for AreaOfInterest {
    fn greatest_lower_bound(&self, other: &Self) -> Self {
        self.0.greatest_lower_bound(other.into()).into()
    }
}

impl UpperSemilattice for AreaOfInterest {
    fn least_upper_bound(&self, other: &Self) -> Self {
        self.0.least_upper_bound(other.into()).into()
    }
}
