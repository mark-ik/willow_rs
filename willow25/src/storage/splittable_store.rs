use core::num::NonZeroU8;

use crate::prelude::*;
use crate::storage::{Store, StoreOrConsumerError};
use ufotofu::prelude::*;

/// An extension to the basic [`Store`] trait, which add the ability to split an [`AreaSlice`] into a number of subslices,
/// such that each subslice [`includes`](Grouping::includes) approximately the same number of [`Entries`](Entry).
pub trait SplittableStore: Store {
    /// Attempts to split the given [`AreaSlice`] into `subslice_count` subslices, such that each subslice
    /// [`includes`](Grouping::includes) approximately the same number of entries. The number of created subslices
    /// is returned.
    ///
    /// The number of subslices created may be fewer than the requested `subslice_count` if the provided [`AreaSlice`]
    /// [includes](Grouping::includes) insufficiently many admissible entries.
    ///
    /// Each computed subslice is passed to the given [`Consumer`], along with a [`Fingerprint`] of the admissable entries
    /// contained within that subslice.
    async fn split<C>(
        &mut self,
        namespace_id: &NamespaceId,
        area_slice: &AreaSlice,
        sublice_count: NonZeroU8,
        c: &mut C,
    ) -> Result<NonZeroU8, StoreOrConsumerError<Self::InternalError, C::Error>>
    where
        // do we also have to return info on the number of entries and their size in each
        // of the splits, to preserve the restrictions given by the max_count and max_size?
        C: Consumer<Item = (AreaSlice, Fingerprint)>;
}
