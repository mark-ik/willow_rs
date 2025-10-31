use core::ops::RangeBounds;

use order_theory::{PredecessorExceptForLeast, SuccessorExceptForGreatest, finite_range};

use crate::prelude::*;

/// A coordinatelike value represents a point in the [three-dimensional willow space](https://willowprotocol.org/specs/grouping-entries/index.html#D3Range) (within a given [namespace](https://willowprotocol.org/specs/data-model/index.html#namespace)).
///
/// This trait does not include the namespace id, because our implementation separates entry storage by namespace from the get-go.
pub trait Coordinatelike<const MCL: usize, const MCC: usize, const MPL: usize, S>:
    Keylike<MCL, MCC, MPL, S>
{
    /// Returns the [timestamp](https://willowprotocol.org/specs/data-model/index.html#entry_timestamp) of `self`.
    fn wdm_timestamp(&self) -> Timestamp;
}

impl<const MCL: usize, const MCC: usize, const MPL: usize, S> Keylike<MCL, MCC, MPL, S>
    for (S, Path<MCL, MCC, MPL>, Timestamp)
{
    fn wdm_subspace_id(&self) -> &S {
        &self.0
    }

    fn wdm_path(&self) -> &Path<MCL, MCC, MPL> {
        &self.1
    }
}

impl<const MCL: usize, const MCC: usize, const MPL: usize, S> Coordinatelike<MCL, MCC, MPL, S>
    for (S, Path<MCL, MCC, MPL>, Timestamp)
{
    fn wdm_timestamp(&self) -> Timestamp {
        self.2
    }
}

/// Methods for working with [`Coordinatelikes`](Coordinatelike).
///
/// This trait is automatically implemented by all types implementing [`Coordinatelike`].
pub trait CoordinatelikeExt<const MCL: usize, const MCC: usize, const MPL: usize, S>:
    Coordinatelike<MCL, MCC, MPL, S> + KeylikeExt<MCL, MCC, MPL, S>
{
    /// Returns whether `self` and `other` describe equal coordinates, i.e., whether their [subspace ids](Keylike::wdm_subspace_id), [paths](Keylike::wdm_path), and [timestamps](Coordinatelike::wdm_timestamp) are all equal.
    ///
    /// # Examples
    ///
    /// ```
    /// use willow_data_model::prelude::*;
    ///
    /// assert!(
    ///     ("alfie", Path::<4, 4, 4>::new(), 25.into())
    ///     .wdm_coordinate_eq(&("alfie", Path::<4, 4, 4>::new(), 25.into()))
    /// );
    /// assert!(
    ///     !("alfie", Path::<4, 4, 4>::new(), 25.into())
    ///     .wdm_coordinate_eq(&("betty", Path::<4, 4, 4>::new(), 25.into()))
    /// );
    /// ```
    fn wdm_coordinate_eq<OtherCoordinate>(&self, other: &OtherCoordinate) -> bool
    where
        OtherCoordinate: Coordinatelike<MCL, MCC, MPL, S>,
        S: PartialEq,
    {
        self.wdm_key_eq(other) && self.wdm_timestamp() == other.wdm_timestamp()
    }

    /// Returns whether `self` and `other` describe non-equal coordinates, i.e., whether their [subspace ids](Keylike::wdm_subspace_id), [paths](Keylike::wdm_path), and [timestamps](Coordinatelike::wdm_timestamp) are not all equal.
    ///
    /// # Examples
    ///
    /// ```
    /// use willow_data_model::prelude::*;
    ///
    /// assert!(
    ///     !("alfie", Path::<4, 4, 4>::new(), 25.into())
    ///     .wdm_coordinate_ne(&("alfie", Path::<4, 4, 4>::new(), 25.into()))
    /// );
    /// assert!(
    ///     ("alfie", Path::<4, 4, 4>::new(), 25.into())
    ///     .wdm_coordinate_ne(&("betty", Path::<4, 4, 4>::new(), 25.into()))
    /// );
    /// ```
    fn wdm_coordinate_ne<OtherCoordinate>(&self, other: &OtherCoordinate) -> bool
    where
        OtherCoordinate: Coordinatelike<MCL, MCC, MPL, S>,
        S: PartialEq,
    {
        self.wdm_key_ne(other) || self.wdm_timestamp() != other.wdm_timestamp()
    }

    /// Returns whether the [timestamps](Coordinatelike::wdm_timestamp) of `self` is included in the given range.
    ///
    /// ```
    /// use willow_data_model::prelude::*;
    ///
    /// assert!(
    ///     ("alfie", Path::<4, 4, 4>::new(), 25.into())
    ///     .wdm_is_included_in_time_range(&(..))
    /// );
    /// assert!(
    ///     !("alfie", Path::<4, 4, 4>::new(), 25.into())
    ///     .wdm_is_included_in_time_range(&(Timestamp::from(26)..))
    /// );
    /// ```
    fn wdm_is_included_in_time_range<R: RangeBounds<Timestamp>>(&self, range: &R) -> bool {
        range.contains(&self.wdm_timestamp())
    }

    /// Returns whether the [timestamp](Coordinatelike::wdm_timestamp) of `self` is included in the [intersection](https://willowprotocol.org/specs/grouping-entries/index.html#range_intersection) of the two given time ranges.
    ///
    /// [TODO example]
    fn wdm_is_included_in_time_range_intersection<R1, R2>(&self, r1: &R1, r2: &R2) -> bool
    where
        R1: RangeBounds<Timestamp>,
        R2: RangeBounds<Timestamp>,
    {
        finite_range::is_in_greatest_lower_bound(&self.wdm_timestamp(), r1, r2)
    }

    /// Returns whether `self` included in the given [`Range3d`].
    ///
    /// [TODO example]
    fn wdm_is_included_in_range_3d(&self, range: &Range3d<MCL, MCC, MPL, S>) -> bool
    where
        S: Clone + Ord + PredecessorExceptForLeast + SuccessorExceptForGreatest,
        Self: Sized,
    {
        range.includes(self)
    }

    /// Returns whether `self` included in the intersection of the two given [`Range3ds`](Range3d).
    ///
    /// [TODO example]
    fn wdm_is_included_in_range_3d_intersection(
        &self,
        r1: &Range3d<MCL, MCC, MPL, S>,
        r2: &Range3d<MCL, MCC, MPL, S>,
    ) -> bool
    where
        S: Clone + Ord + PredecessorExceptForLeast + SuccessorExceptForGreatest,
        Self: Sized,
    {
        r1.does_intersection_include_value(r2, self)
    }
}

impl<const MCL: usize, const MCC: usize, const MPL: usize, S, T> CoordinatelikeExt<MCL, MCC, MPL, S>
    for T
where
    T: Coordinatelike<MCL, MCC, MPL, S>,
{
}
