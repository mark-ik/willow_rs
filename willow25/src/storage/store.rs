use crate::{authorisation::McIngredients, prelude::*};
use core::ops::RangeBounds;
use ufotofu::prelude::*;

/// The most basic trait describing storage for [`Entry`](Entries).
///
/// A `Store` is a collection of entries such that none of them [prefix-prune](https://willowprotocol.org/specs/data-model/index.html#prefix_pruning) each other.
///
/// This trait provides only a very basic set of operations: creation of new entries, querying individual entries and all entries within an [`Area`], local deletion, and accessing (subslices of) payloads. More specialised operations are provided by subtraits.
///
/// Stores must implement [`Clone`], and the expectation is that cloning is cheap and that changes on one clone also affect all other clones. You perform concurrent operations on a store by cloning it and then performing the operations on different clones.
///
/// Important: persistent stores are not required to persist mutations immediately. Call the [`Store::flush`] method to ensure that an operation is persisted.
///
/// Implementations of this trait ands its subtraits must guarantee not to panic, even under adversarial inputs. It must be save to call the methods of a store based on input from an untrusted peer over the network.
pub trait Store {
    /// The type of errors the store implementation might yield on any operation.
    type InternalError;

    /// Creates an [`AuthorisedEntry`] with the given data and payload, and atomically inserts the payload and entry into the store.
    ///
    /// If the new entry would be prefix-pruned immediately by a newer entry already in the store, this method returns `Ok(None)`. If the new entry prefix-prunes older entries in the store, those older entries are automatically removed.
    ///
    /// If the producer does not error, it must yield exactly `payload_length` many items and then the final `()` — otherwise, this method panics. The entry will only be created after the full payload has been obtained from the producer.
    async fn create_entry<Data, P>(
        &mut self,
        data: &Data,
        payload_producer: &mut P,
        payload_length: u64,
        ingredients: &McIngredients,
    ) -> Result<Option<AuthorisedEntry>, CreateEntryError<Self::InternalError, P::Error>>
    where
        Data: ?Sized + Namespaced + Coordinatelike,
        P: BulkProducer<Item = u8, Final = ()>;

    /// Creates an [`Entry`] with the given data and payload, and atomically inserts the payload and entry into the store, unless it would prune one or more older entries.
    ///
    /// If the new entry would be prefix-pruned immediately by a newer entry already in the store, this method returns `Ok(None)`. If the new entry prefix-prunes older entries in the store, the store remains unchanged
    ///
    /// If the producer does not error, it must yield exactly `payload_length` many items and then the final `()` — otherwise, this method panics.
    async fn create_entry_nondestructive<Data, P, H>(
        &mut self,
        data: &Data,
        payload_producer: &mut P,
        payload_length: u64,
        ingredients: &McIngredients,
    ) -> Result<NondestructiveInsert, CreateEntryError<Self::InternalError, P::Error>>
    where
        Data: ?Sized + Namespaced + Coordinatelike,
        P: BulkProducer<Item = u8, Final = ()>;

    /// Inserts a given [`AuthorisedEntry`] into the store.
    ///
    /// If the new entry would be prefix-pruned immediately by a newer entry already in the store, this method returns `Ok(false)`, otherwise `Ok(true)`. If the new entry prefix-prunes older entries in the store, those older entries are automatically removed.
    async fn insert_entry(&mut self, entry: AuthorisedEntry) -> Result<bool, Self::InternalError>;

    /// Removes an entry and its payload from the store. Return `Ok(true)` if data was actually removed, and `Ok(false)` if there was no matching entry in the first place.
    ///
    /// If the `expected_digest` is `Some(pd)`, then the addressed entry is only forgotten if its payload digest is `pd`. If the payload digest does not match, the method returns `Ok(false)`.
    ///
    /// Forgetting is not the same as [pruning](https://willowprotocol.org/specs/data-model/index.html#prefix_pruning)! Subsequent [joins](https://willowprotocol.org/specs/data-model/index.html#store_join) with other [`Store`]s may bring the forgotten entry back.
    async fn forget_entry<K>(
        &mut self,
        namespace_id: &NamespaceId,
        key: &K,
        expected_digest: Option<PayloadDigest>,
    ) -> Result<bool, Self::InternalError>
    where
        K: Keylike;

    /// Removes all entries and their payloads in some [`Area`] from the store.
    ///
    /// Forgetting is not the same as [pruning](https://willowprotocol.org/specs/data-model/index.html#prefix_pruning)! Subsequent [joins](https://willowprotocol.org/specs/data-model/index.html#store_join) with other [`Store`]s may bring forgotten entries back.
    async fn forget_area(
        &mut self,
        namespace_id: &NamespaceId,
        area: &Area,
    ) -> Result<(), Self::InternalError>;

    /// Removes all entries and their payloads in some namespace from the store.
    ///
    /// Forgetting is not the same as [pruning](https://willowprotocol.org/specs/data-model/index.html#prefix_pruning)! Subsequent [joins](https://willowprotocol.org/specs/data-model/index.html#store_join) with other [`Store`]s may bring forgotten entries back.
    async fn forget_namespace(
        &mut self,
        namespace_id: &NamespaceId,
    ) -> Result<(), Self::InternalError>;

    /// Gets an entry (or `None` if there is none) together with a producer its payload (more specifically, the indicated `payload_slice`).
    ///
    /// If the `expected_digest` is `Some(pd)`, then the addressed entry is only returned if its payload digest is `pd`. If the payload digest does not match, the method returns `Ok(None)`.
    ///
    /// If the start of the indicated payload slice is strictly greater than its end, or if its start is strictly greater than the length of the stored payload, the behaviour of this method is unspecified.
    async fn get_entry<K, Slice>(
        &mut self,
        namespace_id: &NamespaceId,
        key: &K,
        expected_digest: Option<PayloadDigest>,
        payload_slice: &Slice,
    ) -> Result<
        Option<(
            AuthorisedEntry,
            impl BulkProducer<Item = u8, Final = (), Error = PayloadProducerError<Self::InternalError>>,
        )>,
        Self::InternalError,
    >
    where
        K: Keylike,
        Slice: RangeBounds<u64>;

    /// Returns a producer of all entries in some [`Area`] from the store.
    async fn get_area(
        &mut self,
        namespace_id: NamespaceId,
        area: Area,
    ) -> impl Producer<Item = AuthorisedEntry, Final = (), Error = Self::InternalError>;

    /// Sets the payload of an entry, all at once, and overwriting any previously stored payload data.
    ///
    /// Returns `true` if everything worked, and `false`
    ///
    /// If the producer does not error, it must yield exactly `payload_length` many bytes and then the final `()` — otherwise, this method panics. The entry will only be created after the full payload has been obtained from the producer.
    async fn set_payload<K, P>(
        &mut self,
        namespace_id: &NamespaceId,
        key: &K,
        payload_producer: &mut P,
        payload_length: u64,
    ) -> Result<(), SetPayloadError<Self::InternalError, P::Error>>
    where
        K: Keylike,
        P: BulkProducer<Item = u8, Final = ()>;

    /// Writes a slice of the payload stored for some entry into the given [`BulkConsumer`].
    ///
    /// The requested slice starts at offset `start` (zero-indexed) and spans `length` many bytes. When the store does not have a requested payload byte available, it instead [closes](ConsumerExt::consume_final) `c`. The method returns how many payload bytes were successfully written into `c`.
    async fn get_payload_slice<K, C>(
        &mut self,
        namespace_id: &NamespaceId,
        key: &K,
        c: &mut C,
        start: u64,
        length: u64,
    ) -> Result<u64, GetPayloadSliceError<Self::InternalError, C::Error>>
    where
        C: BulkConsumer<Item = u8, Final = ()>;

    /// Flushes all prior operations. If the backing storage is persistent, all mutations up to that point will have been successfully persisted after a successful flush.
    async fn flush(&mut self) -> Result<(), Self::InternalError>;
}

/// The possible successful outcomes of non-destructively inserting an [`AuthorisedEntry`] into a [`Store`].
#[derive(Debug, PartialEq, Eq, Clone)]
pub enum NondestructiveInsert {
    /// Inserted the entry, and no other data was pruned.
    Success(AuthorisedEntry),
    /// Inserting an entry would have pruned old entries, so instead the store was not modified at all.
    Prevented,
    /// The inserted entry would be pruned by a newer entry in the store, so it was not inserted in the first place.
    Outdated,
}

/// The errors that can be encountered when producing a payload.
#[derive(Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Clone, Copy)]
pub enum PayloadProducerError<StoreError> {
    /// The store implementation encountered an internal error.
    StoreError(StoreError),
    /// The entry payload has been pruned or was forgotten.
    PayloadWasRemoved,
}

/// The errors that can be encountered when creating an entry (from a producer emitting the payload).
#[derive(Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Clone)]
pub enum CreateEntryError<StoreError, ProducerError> {
    /// The store implementation encountered an internal error.
    StoreError(StoreError),
    /// The payload producer produced a different number of bytes than the claimed length.
    IncorrectPayloadLength,
    /// The payload producer emitted an error.
    ProducerError(ProducerError),
    /// Could not create an authorisation token for the created entry.
    AuthorisationTokenError(DoesNotAuthorise),
}

/// The errors that can be encountered when setting a payload (via [`Store::set_payload`]).
#[derive(Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Clone)]
pub enum SetPayloadError<StoreError, ProducerError> {
    /// The store implementation encountered an internal error.
    StoreError(StoreError),
    /// The payload producer produced a different number of bytes than the claimed length.
    IncorrectPayloadLength,
    /// The payload producer emitted an error.
    ProducerError(ProducerError),
    /// There was no entry in the store for the given namespace and key.
    NoSuchEntry,
    /// The length or digest of the payload did not match the [payload_length](Entrylike::payload_length) or [payload_digest](Entrylike::payload_digest) of the entry.
    MismatchingPayload,
}

/// The errors that can be encountered when getting a slice of a payload (via [`Store::get_payload_slice`]).
#[derive(Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Clone)]
pub enum GetPayloadSliceError<StoreError, ConsumerError> {
    /// The store implementation encountered an internal error.
    StoreError(StoreError),
    /// The payload consumer emitted an error.
    ConsumerError(ConsumerError),
    /// There was no entry in the store for the given namespace and key.
    NoSuchEntry,
}
