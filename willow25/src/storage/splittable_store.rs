use crate::prelude::*;
use crate::storage::{Store, StoreOrConsumerError};
use ufotofu::prelude::*;

/// An extension to the basic [`Store`] trait, which add the ability to split an [`AreaSlice`] into a number of subslices,
/// such that each subslice [`includes`](Grouping::includes) approximately the same number of [`Entries`](Entry).
pub trait SplittableStore: Store {
    //TODO: better words. >.< Perhaps break this up by introducing the explicit notion of
    // an "admissable subset"? (or, "interesting subset")

    /// Attempts to split the given [`AreaSlice`] into approximately `subslice_count` subslices, returning the number
    /// of subslices created.
    ///
    /// Each subslice [`includes`](Grouping::includes) approximately the same number of [Entries](Entry) from the subset
    /// of entries included by the [`AreaSlice`] such that the total number of entries is at most `max_count`, and the sum
    /// of their [`payload_lengths`](Entry::payload_length) is at most `max_size`. If either `max_count` or `max_size` is
    /// passed as [`u64::MAX`], that limit is ignored.
    ///
    /// Each computed subslice is passed to the given [`Consumer`], along with the number of admissable entries within
    /// that subslice, and the total payload length within that subslice. Both the entry count and payload size for
    /// a subslice saturate at [`u64::MAX`].
    ///
    /// This method panics if `subslice_count` is zero.
    async fn split<C>(
        &mut self,
        namespace_id: &NamespaceId,
        area_slice: &AreaSlice,
        // this *could* be a NonZeroU8, which would be more correct but also more annoying?
        sublice_count: u8,
        max_count: u64,
        max_size: u64,
        c: &mut C,
    ) -> Result<u8, StoreOrConsumerError<Self::InternalError, C::Error>>
    where
        // do we also have to return info on the number of entries and their size in each
        // of the splits, to preserve the restrictions given by the max_count and max_size?
        C: Consumer<Item = (AreaSlice, u64, u64)>;
}
