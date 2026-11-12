use crate::prelude::*;
use crate::storage::{Store, StoreOrConsumerError};
use ufotofu::prelude::*;

/// An extension of the basic [`Store`] trait, adding the ability to count and fingerprint [`LengthyAuthorisedEntries`](LengthyAuthorisedEntry) stored within a given [`AreaSlice`].
pub trait SummarisableStore: Store {
    /// Retrieves [`LengthyAuthorisedEntries`](LengthyAuthorisedEntry) from within an [`AreaSlice`] of the given
    /// [namespace](https://willowprotocol.org/specs/data-model/index.html#namespace), and passes them to the provided [`Consumer`].
    ///
    /// The entries passed to the consumer will be the [newest](Entry::is_newer_than) within the area slice, such that the
    /// total number of entries is less than or equal to `max_count`, and that their combined [`payload_length`](Entry::payload_length)
    /// is less than or equal to `max_size`. If either limit is passed as [`u64::MAX`], that limit is ignored.
    async fn get_region<C>(
        &mut self,
        namespace_id: &NamespaceId,
        area_slice: &AreaSlice,
        max_count: u64,
        max_size: u64,
        c: &mut C,
    ) -> Result<(), StoreOrConsumerError<Self::InternalError, C::Error>>
    where
        C: Consumer<Item = LengthyAuthorisedEntry>;

    /// Calculates the [`Fingerprint`] over the [`LengthyAuthorisedEntries`](LengthyAuthorisedEntry) in the given [`AreaSlice`] of the [`Store`].
    ///
    /// The fingerprint is evaluated over the [newest](Entry::is_newer_than) subset of entries in the area slice such that the total number of entries contributing
    /// to the fingerprint is no greater than `max_count`, and the sum of their [payload lengths](`Entry::payload_length`) is not more than `max_size`. If either
    /// limit is passed as [`u64::MAX`], that limit is ignored.
    async fn fingerprint(
        &mut self,
        namespace_id: &NamespaceId,
        area_slice: &AreaSlice,
        max_count: u64,
        max_size: u64,
    ) -> Result<Fingerprint, Self::InternalError>;

    /// Counts the [`Entries`](Entry) within the given [`AreaSlice`] of the [`Store`].
    ///
    /// The count is evaluated over the [newest](Entry::is_newer_than) subset of entries in the area slice such that the
    /// total number of entries is no greater than `max_count`, and the sum of their [payload lengths](`Entry::payload_length`)
    /// is not more than `max_size`. If either limit is passed as [`u64::MAX`], that limit is ignored.
    async fn count_entries(
        &mut self,
        namespace_id: &NamespaceId,
        area_slice: &AreaSlice,
        max_count: u64,
        max_size: u64,
    ) -> Result<u64, Self::InternalError>;

    /// Returns the cumulative [`payload_length`](Entry::payload_length) of [`Entries`](Entry) within the given [`AreaSlice`] of the [`Store`].
    ///
    /// The total size is evaluated over the [newest](Entry::is_newer_than) subset of the entries in the area slice such that
    /// the total number of entries is no greater than `max_count`, and the sum of their [payload lengths](Entry::payload_length)
    /// is not more than `max_size`. If either limit is given as [`u64::MAX`], that limit is ignored.
    async fn size_of_entries(
        &mut self,
        namespace_id: &NamespaceId,
        area_slice: &AreaSlice,
        max_count: u64,
        max_size: u64,
    ) -> Result<u64, Self::InternalError>;

    /// Computes a [`Summary`] of the [`LengthyAuthorisedEntries`](LengthyAuthorisedEntry) in the given [`AreaSlice`] of the [`Store`].
    ///
    /// The summary is evaluated over the [newest](Entry::is_newer_than) subset of entries in the area slice such that the total number
    /// of entries contributing to the summary is no greater than `max_count`, and the sum of their [payload lengths](`Entry::payload_length`)
    /// is not more than `max_size`. If either limit is passed as [`u64::MAX`], that limit is ignored.
    async fn summarise(
        &mut self,
        namespace_id: &NamespaceId,
        region: &AreaSlice,
        max_count: u64,
        max_size: u64,
    ) -> Result<Summary, Self::InternalError>;

    /// Computes the [`AreaSlice`] which [`includes`](Grouping::includes) exactly the [`Entries`](Entry) in the given namespace of `self`
    /// which are included by the given [`AreaOfInterest`].
    async fn area_of_interest_to_area_slice(
        &mut self,
        namespace_id: &NamespaceId,
        area_of_interest: &AreaOfInterest,
    ) -> Result<AreaSlice, Self::InternalError>;
}
