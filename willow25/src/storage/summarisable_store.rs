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
        c: &mut C,
    ) -> Result<(), StoreOrConsumerError<Self::InternalError, C::Error>>
    where
        C: Consumer<Item = LengthyAuthorisedEntry>;

    /// Calculates the [`Fingerprint`] over the [`LengthyAuthorisedEntries`](LengthyAuthorisedEntry) in the given [`AreaSlice`] of the [`Store`].
    async fn fingerprint(
        &mut self,
        namespace_id: &NamespaceId,
        area_slice: &AreaSlice,
    ) -> Result<Fingerprint, Self::InternalError>;

    /// Counts the [`Entries`](Entry) within the given [`AreaSlice`] of the [`Store`].
    async fn count_entries(
        &mut self,
        namespace_id: &NamespaceId,
        area_slice: &AreaSlice,
    ) -> Result<u64, Self::InternalError>;

    /// Returns the cumulative [`payload_length`](Entry::payload_length) of [`Entries`](Entry) within the given [`AreaSlice`] of the [`Store`].
    async fn size_of_entries(
        &mut self,
        namespace_id: &NamespaceId,
        area_slice: &AreaSlice,
    ) -> Result<u64, Self::InternalError>;

    /// Computes a [`Summary`] of the [`LengthyAuthorisedEntries`](LengthyAuthorisedEntry) in the given [`AreaSlice`] of the [`Store`].
    async fn summarise(
        &mut self,
        namespace_id: &NamespaceId,
        region: &AreaSlice,
    ) -> Result<Summary, Self::InternalError>;

    /// Computes an [`AreaSlice`] which [`includes`](Grouping::includes) the [`Entries`](Entry) in the given namespace of `self`
    /// which are included by the given [`AreaOfInterest`].
    async fn area_of_interest_to_area_slice(
        &mut self,
        namespace_id: &NamespaceId,
        area_of_interest: &AreaOfInterest,
    ) -> Result<AreaSlice, Self::InternalError>;
}
