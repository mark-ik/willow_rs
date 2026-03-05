use ufotofu::prelude::*;

use bab_rs::generic::storage::verifiable_streaming::SliceStreamingOptions;

use crate::prelude::*;
use crate::storage::Store;

/// An extension of the basic [`Store`] trait, adding the ability to store partial payloads.
///
/// More specifically, a [`PayloadPrefixStore`] stores one *prefix* of the payload of each entry. It cannot store multiple disjoint subslices of the payload, nor single subslices that aren't prefixes (i.e., don't start from the beginning of the payload). On the upside, these constraints make for a more simple API than if things were more flexible.
///
/// A [`PayloadPrefixStore`] ensures that the prefixes it stores actually belong to the claimed payload, via the [WILLIAM3](https://worm-blossom.github.io/bab/#instantiations_william). Hence, to append data to a payload prefix, it does not suffice to supply merely the raw payload bytes to append: you have to supply a [WILLIAM3 verifiable slice stream](https://worm-blossom.github.io/bab/#slice_verification). See [TODO]
pub trait PayloadPrefixStore: Store {
    /// Appends to the payload prefix stored for some entry, and verifies the integrity of the appended data.
    ///
    /// [TODO] how do I know the `stream_options`? [TODO] describe exactly what `p` must produce.
    async fn append_to_payload_prefix<K, P>(
        namespace_id: &NamespaceId,
        key: &K,
        p: &mut P,
        stream_options: SliceStreamingOptions,
    ) -> Result<(), i16>
    where
        K: Keylike,
        P: BulkProducer<Item = u8, Final = ()>;
}
