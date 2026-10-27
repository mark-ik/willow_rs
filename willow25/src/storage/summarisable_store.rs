use crate::prelude::*;
use crate::storage::{Store, StoreOrConsumerError};
use ufotofu::prelude::*;

/// An extension of the basic [`Store`] trait, adding the ability to count and fingerprint [`LengthyAuthorisedEntries`](LengthyAuthorisedEntry) stored within a given [`AreaSlice`].
pub trait SummarisableStore: Store {
    /// Retrieves [`LengthyAuthorisedEntries`](LengthyAuthorisedEntry) from within a [`Reconcilable`] `region` of the given
    /// [namespace](https://willowprotocol.org/specs/data-model/index.html#namespace), and provides them to the provided [`Consumer`].
    ///
    /// Entries are consumed in order of decreasing [`Timestamp`] until one of the following occurs:
    /// - the requested `max_count` of entries have been consumed, or
    /// - consuming the next entry would cause the combined [`payload_length`](Entry::payload_length) of consumed entries to exceed the requested `max_size`, or
    /// - all entries in the region have been consumed.
    async fn get_region<R, C>(
        &mut self,
        namespace_id: &NamespaceId,
        region: &R,
        max_count: u64,
        max_size: u64,
        c: &mut C,
    ) -> Result<(), StoreOrConsumerError<Self::InternalError, C::Error>>
    where
        R: Reconcilable,
        C: Consumer<Item = LengthyAuthorisedEntry>;

    /// Calculates the [`Fingerprint`] over the [`LengthyAuthorisedEntries`](LengthyAuthorisedEntry) in the given [`Reconcilable`] `region` of the [`Store`].
    ///
    /// The fingerprint is evaluated over the [newest](Entry::is_newer_than) subset of entries in the region such that the total number of entries contributing
    /// to the fingerprint is no greater than `max_count`, and the sum of their [payload lengths](`Entry::payload_length`) is not more
    /// than `max_size`.
    async fn fingerprint<R>(
        &mut self,
        namespace_id: &NamespaceId,
        region: &R,
        max_count: u64,
        max_size: u64,
    ) -> Result<Fingerprint, Self::InternalError>
    where
        R: Reconcilable;

    /// Counts the [`Entries`](Entry) within the given [`Reconcilable`] `region` of the [`Store`].
    ///
    /// The count is evaluated over the [newest](Entry::is_newer_than) subset of entries in the region such that the
    /// total number of entries is no greater than `max_count`, and the sum of their [payload lengths](`Entry::payload_length`)
    /// is not more than `max_size`.
    async fn count_entries<R>(
        &mut self,
        namespace_id: &NamespaceId,
        region: &R,
        max_count: u64,
        max_size: u64,
    ) -> Result<u64, Self::InternalError>
    where
        R: Reconcilable;

    /// Computes a [`Summary`] of the [`LengthyAuthorisedEntries`](LengthyAuthorisedEntry) in the given [`Reconcilable`] `region` of the [`Store`].
    ///
    /// The summary is evaluated over the [newest](Entry::is_newer_than) subset of entries in the region such that the total number
    /// of entries contributing to the summary is no greater than `max_count`, and the sum of their [payload lengths](`Entry::payload_length`)
    /// is not more than `max_size`.
    async fn summarise<R>(
        &mut self,
        namespace_id: &NamespaceId,
        region: &R,
        max_count: u64,
        max_size: u64,
    ) -> Result<Summary, Self::InternalError>
    where
        R: Reconcilable;
}
