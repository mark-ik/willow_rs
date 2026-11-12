use core::{convert::Infallible, num::NonZeroU8};

use crate::{
    authorisation::PossiblyAuthorisedEntry,
    prelude::*,
    storage::{
        AppendToPayloadPrefixError, GetPayloadSliceError, GetVerifiableStreamError,
        InternalOrNoSuchEntryError, PayloadPrefixStore, Store, StoreOrConsumerError,
        splittable_store::SplittableStore,
        store::{CreateEntryError, NondestructiveInsert},
    },
};
use bab_rs::{
    CHUNK_SIZE,
    generic::storage::{
        backend_memory::{InMemoryBackend, KeyState},
        single_slice_store::SliceStreamResumptionInfo,
        storage_backend::{OperationsError, WriteToConsumerError},
        units::*,
        verifiable_streaming::{
            EmitSliceStreamError, IngestSliceStreamError, SliceStreamingOptions,
        },
    },
    storage::SingleSliceStore,
};
use frugal_async::RwLock;
use order_theory::{GreatestElement, LeastElement, TrySuccessor};
use std::{collections::BTreeMap, rc::Rc};
use ufotofu::{consumer::compat::fn_mut::ClosureConsumer, prelude::*};
use unwrap_infallible::UnwrapInfallible;

/// All the data in a key ([`Keylike`]), but in owned form.
///
/// Using this is kinda hacky/inefficient, but the Bab APIs require it and there wasn't really a sensible way for adjusting them.
#[derive(Debug, PartialEq, Eq, PartialOrd, Ord, Clone, Hash)]
pub(crate) struct OwnedNamespacedKey {
    pub(crate) namespace_id: NamespaceId,
    pub(crate) subspace_id: SubspaceId,
    pub(crate) path: Path,
}

/// A non-persistent, in-memory Willow store implementation.
#[derive(Debug)]
pub struct MemoryStore {
    rc: Rc<RwLock<Store_>>,
}

impl MemoryStore {
    /// Creates a new, empty Willow store.
    pub fn new() -> Self {
        MemoryStore {
            rc: Rc::new(RwLock::new(Store_::new())),
        }
    }

    async fn create_entry_impl<P>(
        &mut self,
        namespace_id: &NamespaceId,
        subspace_id: &SubspaceId,
        path: &Path,
        timestamp: Timestamp,
        payload_producer: &mut P,
        payload_length: u64,
        write_capability: &WriteCapability,
        secret: &SubspaceSecret,
        nondestructive: bool,
    ) -> Result<NondestructiveInsert, CreateEntryError<Infallible>>
    where
        P: BulkProducer<Item = u8>,
    {
        let mut store = self.rc.write().await;

        let owned_key = OwnedNamespacedKey {
            namespace_id: namespace_id.clone(),
            subspace_id: subspace_id.clone(),
            path: path.clone(),
        };

        let (payload_store, digest) = SingleSliceStore::create_and_initialise(
            &mut store.bab_key_state,
            owned_key,
            payload_length,
            payload_producer,
        )
        .await
        .unwrap(/* Infallible */);

        let entry: Entry = Entry::builder()
            .namespace_id(namespace_id.clone())
            .subspace_id(subspace_id.clone())
            .path(path.clone())
            .timestamp(timestamp)
            .payload_digest(PayloadDigest(digest.into()))
            .payload_length(payload_length)
            .build();

        let entry = entry
            .into_authorised_entry(write_capability, secret)
            .map_err(|_| CreateEntryError::AuthorisationTokenError)?;

        Ok(store.do_insert_entry(entry, nondestructive, payload_store))
    }

    /// Writes all [`NamespaceId`]s for which there is an entry of that `namespace_id` in the store into the consumer.
    pub async fn namespaces<C>(
        &self,
        consumer: &mut C,
    ) -> Result<(), StoreOrConsumerError<Infallible, C::Error>>
    where
        C: Consumer<Item = NamespaceId>,
    {
        let store = self.rc.read().await;

        for namespace_id in store.namespaces.keys() {
            consumer
                .consume_item(namespace_id.clone())
                .await
                .map_err(StoreOrConsumerError::ConsumerError)?;
        }

        Ok(())
    }

    /// Writes all [`SubspaceId`]s for which there is an entry of that `subspace_id` and of the given [`NamespaceId`] in the store into the consumer.
    pub async fn subspaces<C>(
        &self,
        namespace_id: &NamespaceId,
        consumer: &mut C,
    ) -> Result<(), StoreOrConsumerError<Infallible, C::Error>>
    where
        C: Consumer<Item = SubspaceId>,
    {
        let store = self.rc.read().await;

        match store.namespaces.get(namespace_id) {
            None => return Ok(()),
            Some(namespace_store) => {
                for subspace_id in namespace_store.subspaces.keys() {
                    consumer
                        .consume_item(subspace_id.clone())
                        .await
                        .map_err(StoreOrConsumerError::ConsumerError)?;
                }
            }
        }

        Ok(())
    }
}

impl Default for MemoryStore {
    fn default() -> Self {
        Self::new()
    }
}

impl Store for MemoryStore {
    type InternalError = Infallible;

    async fn create_entry<P>(
        &mut self,
        namespace_id: &NamespaceId,
        subspace_id: &SubspaceId,
        path: &Path,
        timestamp: Timestamp,
        payload_producer: &mut P,
        payload_length: u64,
        write_capability: &WriteCapability,
        secret: &SubspaceSecret,
    ) -> Result<Option<AuthorisedEntry>, CreateEntryError<Self::InternalError>>
    where
        P: ufotofu::BulkProducer<Item = u8>,
    {
        match self
            .create_entry_impl(
                namespace_id,
                subspace_id,
                path,
                timestamp,
                payload_producer,
                payload_length,
                write_capability,
                secret,
                false,
            )
            .await?
        {
            NondestructiveInsert::Success(yay) => Ok(Some(yay)),
            NondestructiveInsert::Outdated => Ok(None),
            NondestructiveInsert::Prevented => unreachable!(),
        }
    }

    async fn create_entry_nondestructive<P>(
        &mut self,
        namespace_id: &NamespaceId,
        subspace_id: &SubspaceId,
        path: &Path,
        timestamp: Timestamp,
        payload_producer: &mut P,
        payload_length: u64,
        write_capability: &WriteCapability,
        secret: &SubspaceSecret,
    ) -> Result<NondestructiveInsert, CreateEntryError<Self::InternalError>>
    where
        P: ufotofu::BulkProducer<Item = u8>,
    {
        self.create_entry_impl(
            namespace_id,
            subspace_id,
            path,
            timestamp,
            payload_producer,
            payload_length,
            write_capability,
            secret,
            true,
        )
        .await
    }

    // async fn insert_entry_with_payload<P>(
    //     &mut self,
    //     entry: AuthorisedEntry,
    //     payload_producer: &mut P,
    //     payload_length: u64,
    // ) -> Result<bool, Self::InternalError>
    // where
    //     P: BulkProducer<Item = u8>,
    // {
    //     let mut store = self.rc.write().await;

    //     if store.will_be_pruned(&entry) {
    //         return Ok(false);
    //     }

    //     let owned_key = OwnedNamespacedKey {
    //         namespace_id: entry.namespace_id().clone(),
    //         subspace_id: entry.subspace_id().clone(),
    //         path: entry.path().clone(),
    //     };

    //     let (payload_store, digest) = SingleSliceStore::create_and_initialise(
    //         &mut store.bab_key_state,
    //         owned_key,
    //         payload_length,
    //         payload_producer,
    //     )
    //     .await?;

    //     if &PayloadDigest(digest.into()) != entry.payload_digest() {
    //         panic!(
    //             "payload producer must yield a payload that hashes to the claimed digest of the entry"
    //         );
    //     }

    //     match store.do_insert_entry(entry, false, payload_store) {
    //         NondestructiveInsert::Success(_) => Ok(true),
    //         NondestructiveInsert::Outdated => Ok(false),
    //         NondestructiveInsert::Prevented => unreachable!(),
    //     }
    // }

    async fn insert_entry(&mut self, entry: AuthorisedEntry) -> Result<bool, Self::InternalError> {
        // Check whether we are already storing this entry. If we are, we have no work to do!
        if let Some(existing_entry) = self
            .get_entry(
                entry.namespace_id(),
                &entry,
                Some(entry.payload_digest().clone()),
            )
            .await?
            && existing_entry == entry
        {
            return Ok(true);
        }

        let mut store = self.rc.write().await;

        let owned_key = OwnedNamespacedKey {
            namespace_id: entry.namespace_id().clone(),
            subspace_id: entry.subspace_id().clone(),
            path: entry.path().clone(),
        };

        let payload_store = SingleSliceStore::create(
            &mut store.bab_key_state,
            owned_key,
            entry.payload_digest().clone().into_bytes().into(),
            entry.payload_length(),
            0,
            string_length_to_chunk_count::<CHUNK_SIZE>(entry.payload_length()),
        )
        .await?;

        match store.do_insert_entry(entry, false, payload_store) {
            NondestructiveInsert::Outdated => Ok(false),
            NondestructiveInsert::Prevented => unreachable!(),
            NondestructiveInsert::Success(_yay) => Ok(true),
        }
    }

    async fn forget_entry<K>(
        &mut self,
        namespace_id: &NamespaceId,
        key: &K,
        expected_digest: Option<PayloadDigest>,
    ) -> Result<bool, Self::InternalError>
    where
        K: Keylike,
    {
        let mut store = self.rc.write().await;

        let namespace_store = store.get_or_create_namespace_store(namespace_id);

        let subspace_store = namespace_store.get_or_create_subspace_store(key.subspace_id());

        let found = subspace_store.entries.get(key.path());

        match found {
            None => Ok(false),
            Some(entry) => {
                if let Some(expected) = expected_digest
                    && entry.payload_digest != expected
                {
                    return Ok(false);
                }

                let owned_key = OwnedNamespacedKey {
                    namespace_id: namespace_id.clone(),
                    subspace_id: key.subspace_id().clone(),
                    path: key.path().clone(),
                };

                let removed_from_subspace_store =
                    subspace_store.entries.remove(key.path()).is_some();

                SingleSliceStore::<InMemoryBackend<_>>::delete(
                    &mut store.bab_key_state,
                    &owned_key,
                )
                .await
                .unwrap_infallible();

                Ok(removed_from_subspace_store)
            }
        }
    }

    async fn forget_area(
        &mut self,
        namespace_id: &NamespaceId,
        area: &Area,
    ) -> Result<(), Self::InternalError> {
        let entries_to_forget = {
            let mut store = self.rc.write().await;

            let namespace_store = store.get_or_create_namespace_store(namespace_id);

            // Here we collect all entries we need to forget.
            let mut entries_to_forget = vec![];

            match area.subspace() {
                Some(subspace_id) => {
                    // Collect entries to forget for a single-subspace area.
                    let subspace_store = namespace_store.get_or_create_subspace_store(subspace_id);

                    for (path, entry) in subspace_store.entries.iter() {
                        if !area.times().includes_value(&entry.timestamp) {
                            continue;
                        }

                        if path.is_prefixed_by(area.path()) {
                            entries_to_forget.push((subspace_id.clone(), path.clone()));
                        }
                    }
                }
                None => {
                    // Collect entries to forget for an all-subspaces area.
                    for (subspace_id, subspace_store) in namespace_store.subspaces.iter() {
                        for (path, entry) in subspace_store.entries.iter() {
                            if !area.times().includes_value(&entry.timestamp) {
                                continue;
                            }

                            if path.is_prefixed_by(area.path()) {
                                entries_to_forget.push((subspace_id.clone(), path.clone()));
                            }
                        }
                    }
                }
            }

            entries_to_forget
        };

        // And finally, forget the collected entries.
        for forget_this in entries_to_forget {
            self.forget_entry(namespace_id, &forget_this, None)
                .await
                .expect("cannot fail when `expected_digest` is `None`");
        }

        Ok(())
    }

    async fn forget_namespace(
        &mut self,
        namespace_id: &NamespaceId,
    ) -> Result<(), Self::InternalError> {
        let mut store = self.rc.write().await;

        // A persistent store would also have to actively delete the Bab-based backing storage of all payloads.
        store.namespaces.remove(namespace_id);

        Ok(())
    }

    async fn get_entry<K>(
        &mut self,
        namespace_id: &NamespaceId,
        key: &K,
        expected_digest: Option<PayloadDigest>,
    ) -> Result<Option<AuthorisedEntry>, Self::InternalError>
    where
        K: Keylike,
    {
        let store = self.rc.read().await;

        let namespace_store = match store.get_namespace_store(namespace_id) {
            Some(namespace_store) => namespace_store,
            None => return Ok(None),
        };

        let subspace_store = match namespace_store.get_subspace_store(key.subspace_id()) {
            Some(subspace_store) => subspace_store,
            None => return Ok(None),
        };

        match subspace_store.entries.get(key.path()) {
            None => Ok(None),
            Some(found) => {
                if let Some(expected) = expected_digest
                    && found.payload_digest != expected
                {
                    return Ok(None);
                }

                let entry = Entry::builder()
                    .namespace_id(namespace_id.clone())
                    .subspace_id(key.subspace_id().clone())
                    .path(key.path().clone())
                    .timestamp(found.timestamp)
                    .payload_length(found.payload_length)
                    .payload_digest(found.payload_digest.clone())
                    .build();

                // SAFETY: we checked authorisation upon insertion.
                let authed = unsafe {
                    PossiblyAuthorisedEntry::new(entry, found.authorisation_token.clone())
                        .into_authorised_entry_unchecked()
                };

                Ok(Some(authed))
            }
        }
    }

    async fn get_entry_and_payload_slice<K, C>(
        &mut self,
        namespace_id: &NamespaceId,
        key: &K,
        expected_digest: Option<PayloadDigest>,
        payload_slice_start: ByteIndex,
        payload_slice_length: ByteCount,
        c: &mut C,
    ) -> Result<
        Option<(AuthorisedEntry, ByteCount)>,
        StoreOrConsumerError<Self::InternalError, C::Error>,
    >
    where
        K: Keylike,
        C: BulkConsumer<Item = u8>,
    {
        // For the most part, this is the same as `get_entry`.
        let mut store = self.rc.write().await;

        let namespace_store = store.get_or_create_namespace_store(namespace_id);

        let subspace_store = namespace_store.get_or_create_subspace_store(key.subspace_id());

        match subspace_store.entries.get_mut(key.path()) {
            None => Ok(None),
            Some(found) => {
                if let Some(expected) = expected_digest
                    && found.payload_digest != expected
                {
                    return Ok(None);
                }

                let entry = Entry::builder()
                    .namespace_id(namespace_id.clone())
                    .subspace_id(key.subspace_id().clone())
                    .path(key.path().clone())
                    .timestamp(found.timestamp)
                    .payload_length(found.payload_length)
                    .payload_digest(found.payload_digest.clone())
                    .build();

                // SAFETY: we checked authorisation upon insertion.
                let authed = unsafe {
                    PossiblyAuthorisedEntry::new(entry, found.authorisation_token.clone())
                        .into_authorised_entry_unchecked()
                };

                // Here we diverge from the implementation of `get_entry`, to write the payload into `c`.
                match found
                    .payload
                    .get_data(c, payload_slice_start, payload_slice_length)
                    .await
                {
                    Ok(bytecount) => Ok(Some((authed, bytecount))),
                    Err(WriteToConsumerError::StorageError(OperationsError::StorageDeleted)) => {
                        Ok(Some((authed, 0)))
                    }
                    Err(WriteToConsumerError::StorageError(OperationsError::Internal {
                        err,
                        ..
                    })) => match err {},
                    Err(WriteToConsumerError::ConsumerError(err)) => {
                        Err(StoreOrConsumerError::ConsumerError(err))
                    }
                }
            }
        }
    }

    async fn get_area<C>(
        &mut self,
        namespace_id: &NamespaceId,
        area: &Area,
        c: &mut C,
    ) -> Result<(), StoreOrConsumerError<Self::InternalError, C::Error>>
    where
        C: Consumer<Item = AuthorisedEntry>,
    {
        let store = self.rc.read().await;

        let namespace_store = match store.get_namespace_store(namespace_id) {
            Some(namespace_store) => namespace_store,
            None => return Ok(()),
        };

        match area.subspace() {
            Some(subspace_id) => {
                // Write entries for a single-subspace area.
                let subspace_store = match namespace_store.get_subspace_store(subspace_id) {
                    Some(subspace_store) => subspace_store,
                    None => return Ok(()),
                };

                for (path, entry) in subspace_store.entries.iter() {
                    if !area.times().includes_value(&entry.timestamp) {
                        continue;
                    }

                    if path.is_prefixed_by(area.path()) {
                        let new_entry = Entry::builder()
                            .namespace_id(namespace_id.clone())
                            .subspace_id(subspace_id.clone())
                            .path(path.clone())
                            .timestamp(entry.timestamp)
                            .payload_length(entry.payload_length)
                            .payload_digest(entry.payload_digest.clone())
                            .build();

                        // SAFETY: we checked authorisation upon insertion.
                        let authed = unsafe {
                            PossiblyAuthorisedEntry::new(
                                new_entry,
                                entry.authorisation_token.clone(),
                            )
                            .into_authorised_entry_unchecked()
                        };

                        c.consume_item(authed)
                            .await
                            .map_err(StoreOrConsumerError::ConsumerError)?;
                    }
                }
            }
            None => {
                // Write entries for an all-subspaces area.
                for (subspace_id, subspace_store) in namespace_store.subspaces.iter() {
                    for (path, entry) in subspace_store.entries.iter() {
                        if !area.times().includes_value(&entry.timestamp) {
                            continue;
                        }

                        if path.is_prefixed_by(area.path()) {
                            let new_entry = Entry::builder()
                                .namespace_id(namespace_id.clone())
                                .subspace_id(subspace_id.clone())
                                .path(path.clone())
                                .timestamp(entry.timestamp)
                                .payload_length(entry.payload_length)
                                .payload_digest(entry.payload_digest.clone())
                                .build();

                            // SAFETY: we checked authorisation upon insertion.
                            let authed = unsafe {
                                PossiblyAuthorisedEntry::new(
                                    new_entry,
                                    entry.authorisation_token.clone(),
                                )
                                .into_authorised_entry_unchecked()
                            };

                            c.consume_item(authed)
                                .await
                                .map_err(StoreOrConsumerError::ConsumerError)?;
                        }
                    }
                }
            }
        }

        Ok(())
    }

    async fn flush(&mut self) -> Result<(), Self::InternalError> {
        // Note that this in-memory store has no need to ever flush payloads (flushing the in-memory backend of Bab is a no-op), but a persistent implementation *does* need to ensure that data is persisted. This could be accomplished either by maintaining a set of all payloads that require flushing and then draining that set here, or by eagerly flushing payload storage in every method that mutates a payload.
        Ok(())
    }

    async fn get_payload_slice<K, C>(
        &mut self,
        namespace_id: &NamespaceId,
        key: &K,
        expected_digest: Option<PayloadDigest>,
        start: ByteIndex,
        length: ByteCount,
        c: &mut C,
    ) -> Result<u64, GetPayloadSliceError<Self::InternalError, C::Error>>
    where
        K: Keylike,
        C: BulkConsumer<Item = u8>,
    {
        let mut store = self.rc.write().await;

        let namespace_store = store.get_or_create_namespace_store(namespace_id);

        let subspace_store = namespace_store.get_or_create_subspace_store(key.subspace_id());

        match subspace_store.entries.get_mut(key.path()) {
            None => Err(GetPayloadSliceError::NoSuchEntry),
            Some(found) => {
                if let Some(expected) = expected_digest
                    && found.payload_digest != expected
                {
                    return Err(GetPayloadSliceError::NoSuchEntry);
                }

                match found.payload.get_data(c, start, length).await {
                    Ok(amount_written) => Ok(amount_written),
                    Err(WriteToConsumerError::StorageError(OperationsError::StorageDeleted)) => {
                        Ok(0)
                    }
                    Err(WriteToConsumerError::StorageError(OperationsError::Internal {
                        err,
                        ..
                    })) => match err {},
                    Err(WriteToConsumerError::ConsumerError(err)) => {
                        Err(GetPayloadSliceError::ConsumerError(err))
                    }
                }
            }
        }
    }
}

impl PayloadPrefixStore for MemoryStore {
    async fn append_to_payload_prefix<K, P>(
        &mut self,
        namespace_id: &NamespaceId,
        key: &K,
        p: &mut P,
        stream_options: SliceStreamingOptions,
    ) -> Result<(), AppendToPayloadPrefixError<P::Error, Self::InternalError>>
    where
        K: Keylike,
        P: BulkProducer<Item = u8>,
    {
        let mut store = self.rc.write().await;

        let namespace_store = store.get_or_create_namespace_store(namespace_id);

        let subspace_store = namespace_store.get_or_create_subspace_store(key.subspace_id());

        match subspace_store.entries.get_mut(key.path()) {
            None => Err(AppendToPayloadPrefixError::NoSuchEntry),
            Some(found) => {
                found
                    .payload
                    .append_data(p, stream_options)
                    .await
                    .map_err(|err| match err {
                        IngestSliceStreamError::ProducerError { producer_err, .. } => {
                            AppendToPayloadPrefixError::ProducerError(producer_err)
                        }
                        IngestSliceStreamError::UnexpectedEndOfStream { .. } => {
                            AppendToPayloadPrefixError::UnexpectedEndOfStream
                        }
                        IngestSliceStreamError::StorageBackendError {
                            storage_error: ops_error,
                            ..
                        } => match ops_error {
                            OperationsError::StorageDeleted => {
                                AppendToPayloadPrefixError::VerificationError
                            }
                            OperationsError::Internal { err, .. } => match err {},
                        },
                        IngestSliceStreamError::VerificationError { .. } => {
                            AppendToPayloadPrefixError::VerificationError
                        }
                    })?;

                Ok(())
            }
        }
    }

    async fn length_of_payload_prefix<K>(
        &mut self,
        namespace_id: &NamespaceId,
        key: &K,
        expected_digest: Option<PayloadDigest>,
    ) -> Result<ByteCount, InternalOrNoSuchEntryError<Self::InternalError>>
    where
        K: Keylike,
    {
        let mut store = self.rc.write().await;

        let namespace_store = store.get_or_create_namespace_store(namespace_id);

        let subspace_store = namespace_store.get_or_create_subspace_store(key.subspace_id());

        match subspace_store.entries.get_mut(key.path()) {
            None => Err(InternalOrNoSuchEntryError::NoSuchEntry),
            Some(found) => {
                if let Some(expected) = expected_digest
                    && found.payload_digest != expected
                {
                    return Err(InternalOrNoSuchEntryError::NoSuchEntry);
                }

                match found.payload.metadata().slice_stream_resumption_info() {
                    None => Ok(found.payload_length),
                    Some(info) => Ok(info.start_chunk * CHUNK_SIZE as u64),
                }
            }
        }
    }

    async fn prefix_stream_resumption_info<K>(
        &mut self,
        namespace_id: &NamespaceId,
        key: &K,
        expected_digest: Option<PayloadDigest>,
    ) -> Result<Option<SliceStreamResumptionInfo>, InternalOrNoSuchEntryError<Self::InternalError>>
    where
        K: Keylike,
    {
        let mut store = self.rc.write().await;

        let namespace_store = store.get_or_create_namespace_store(namespace_id);

        let subspace_store = namespace_store.get_or_create_subspace_store(key.subspace_id());

        match subspace_store.entries.get_mut(key.path()) {
            None => Err(InternalOrNoSuchEntryError::NoSuchEntry),
            Some(found) => {
                if let Some(expected) = expected_digest
                    && found.payload_digest != expected
                {
                    return Err(InternalOrNoSuchEntryError::NoSuchEntry);
                }

                Ok(found.payload.metadata().slice_stream_resumption_info())
            }
        }
    }

    async fn get_verifiable_stream<K, C>(
        &mut self,
        namespace_id: &NamespaceId,
        key: &K,
        expected_digest: Option<PayloadDigest>,
        start: ChunkIndex,
        length: ChunkCount,
        stream_options: SliceStreamingOptions,
        c: &mut C,
    ) -> Result<ByteCount, GetVerifiableStreamError<C::Error, Self::InternalError>>
    where
        K: Keylike,
        C: BulkConsumer<Item = u8>,
    {
        let mut store = self.rc.write().await;

        let namespace_store = store.get_or_create_namespace_store(namespace_id);

        let subspace_store = namespace_store.get_or_create_subspace_store(key.subspace_id());

        match subspace_store.entries.get_mut(key.path()) {
            None => Err(GetVerifiableStreamError::NoSuchEntry),
            Some(found) => {
                if let Some(expected) = expected_digest
                    && found.payload_digest != expected
                {
                    return Err(GetVerifiableStreamError::NoSuchEntry);
                }

                match found
                    .payload
                    .get_verifiable_stream(c, start, length, stream_options)
                    .await
                {
                    Ok(bytecount) => Ok(bytecount),
                    Err(EmitSliceStreamError::StorageBackendError(
                        OperationsError::StorageDeleted,
                    )) => Ok(0),
                    Err(EmitSliceStreamError::StorageBackendError(OperationsError::Internal {
                        err,
                        ..
                    })) => match err {},
                    Err(EmitSliceStreamError::ConsumerError(err)) => {
                        Err(GetVerifiableStreamError::ConsumerError(err))
                    }
                }
            }
        }
    }
}

impl SummarisableStore for MemoryStore {
    async fn get_region<C>(
        &mut self,
        namespace_id: &NamespaceId,
        area_slice: &AreaSlice,
        max_count: u64,
        max_size: u64,
        c: &mut C,
    ) -> Result<(), StoreOrConsumerError<Self::InternalError, C::Error>>
    where
        C: Consumer<Item = LengthyAuthorisedEntry>,
    {
        let mut collected = Vec::new();

        let store = self.rc.write().await;

        let Some(namespace_store) = store.namespaces.get(namespace_id) else {
            return Ok(());
        };

        let path = area_slice.path().clone();

        let path_range = match area_slice.path().greater_but_not_prefixed() {
            Some(end) => PathRange::new_closed(path, end),
            None => PathRange::new_open(path),
        };

        let mut collect_slice_from_subspace =
            |subspace_id: &SubspaceId, subspace_store: &SubspaceStore| {
                for (path, entry) in subspace_store.entries.range(&path_range) {
                    let path = path.clone();
                    let subspace_id = subspace_id.clone();

                    let reconciliation_index = (entry.timestamp, path, subspace_id);

                    if !area_slice.includes(&reconciliation_index) {
                        continue;
                    }

                    let (_, path, subspace_id) = reconciliation_index;

                    let available_bytes =
                        match entry.payload.metadata().slice_stream_resumption_info() {
                            // TODO: Handle the u64 <-> usize thing properly
                            Some(info) => info.start_chunk * CHUNK_SIZE as u64,
                            None => entry.payload_length,
                        };

                    let authorisation = entry.authorisation_token.clone();

                    let entry = Entry::builder()
                        .namespace_id(namespace_id.clone())
                        .subspace_id(subspace_id)
                        .path(path)
                        .timestamp(entry.timestamp)
                        .payload_length(entry.payload_length)
                        .payload_digest(entry.payload_digest.clone())
                        .build();

                    // SAFETY: This entry was authorised by this authorisation token when it was inserted into the store.
                    let authorised_entry = unsafe {
                        PossiblyAuthorisedEntry::new(entry, authorisation)
                            .into_authorised_entry_unchecked()
                    };

                    let lengthy_authorised_entry =
                        LengthyAuthorisedEntry::new(authorised_entry, available_bytes);

                    collected.push(lengthy_authorised_entry);
                }
            };

        if let Some(subspace_id) = area_slice.subspace() {
            let Some(subspace_store) = namespace_store.get_subspace_store(subspace_id) else {
                return Ok(());
            };
            collect_slice_from_subspace(subspace_id, subspace_store)
        } else {
            for (subspace_id, subspace_store) in &namespace_store.subspaces {
                collect_slice_from_subspace(subspace_id, subspace_store)
            }
        }

        collected.sort_by(|a, b| b.cmp_recency(a));
        let mut total_count = 0;
        let mut total_size = 0;

        for entry in collected {
            total_count += 1;
            total_size += entry.payload_length();

            if (total_count > max_count && max_count < u64::MAX)
                || (total_size > max_size && max_size < u64::MAX)
            {
                break;
            }
            c.consume_item(entry)
                .await
                .map_err(StoreOrConsumerError::ConsumerError)?
        }

        Ok(())
    }

    async fn fingerprint(
        &mut self,
        namespace_id: &NamespaceId,
        area_slice: &AreaSlice,
        max_count: u64,
        max_size: u64,
    ) -> Result<Fingerprint, Self::InternalError> {
        let mut fingerprint = Fingerprint::neutral();

        let accumulate = async |value: Either<LengthyAuthorisedEntry, Infallible>| {
            let Left(entry) = value;

            fingerprint.combine_in_place(&Fingerprint::new(&entry));
            Ok::<(), Infallible>(())
        };

        let mut accumulator = ClosureConsumer::new(accumulate);

        let Ok(()) = self
            .get_region(
                namespace_id,
                area_slice,
                max_count,
                max_size,
                &mut accumulator,
            )
            .await;

        Ok(fingerprint)
    }

    async fn count_entries(
        &mut self,
        namespace_id: &NamespaceId,
        area_slice: &AreaSlice,
        max_count: u64,
        max_size: u64,
    ) -> Result<u64, Self::InternalError> {
        let mut count = 0;

        let accumulate = async |_value: Either<LengthyAuthorisedEntry, Infallible>| {
            count += 1;
            Ok::<(), Infallible>(())
        };

        let mut accumulator = ClosureConsumer::new(accumulate);

        let Ok(()) = self
            .get_region(
                namespace_id,
                area_slice,
                max_count,
                max_size,
                &mut accumulator,
            )
            .await;

        Ok(count)
    }

    async fn size_of_entries(
        &mut self,
        namespace_id: &NamespaceId,
        area_slice: &AreaSlice,
        max_count: u64,
        max_size: u64,
    ) -> Result<u64, Self::InternalError> {
        let mut size = 0u64;

        let accumulate =
            async |value: Either<LengthyAuthorisedEntry, Infallible>| -> Result<(), Infallible> {
                let Left(entry) = value;
                size += entry.payload_length();
                Ok(())
            };

        let mut accumulator = ClosureConsumer::new(accumulate);

        let Ok(()) = self
            .get_region(
                namespace_id,
                area_slice,
                max_count,
                max_size,
                &mut accumulator,
            )
            .await;

        Ok(size)
    }
    async fn summarise(
        &mut self,
        namespace_id: &NamespaceId,
        area_slice: &AreaSlice,
        max_count: u64,
        max_size: u64,
    ) -> Result<Summary, Self::InternalError> {
        let mut summary = Summary::neutral();

        let accumulate = async |value: Either<LengthyAuthorisedEntry, Infallible>| {
            let Left(entry) = value;
            summary.combine_in_place(&Summary::new(&entry));
            Ok::<(), Infallible>(())
        };

        let mut accumulator = ClosureConsumer::new(accumulate);

        let Ok(()) = self
            .get_region(
                namespace_id,
                area_slice,
                max_count,
                max_size,
                &mut accumulator,
            )
            .await;

        Ok(summary)
    }

    async fn area_of_interest_to_area_slice(
        &mut self,
        namespace_id: &NamespaceId,
        area_of_interest: &AreaOfInterest,
    ) -> Result<AreaSlice, Self::InternalError> {
        let mut least_index = ReconciliationIndex::greatest();
        let mut greatest_index = ReconciliationIndex::least();

        let filter = async |value: Either<_, Infallible>| {
            let Left(entry) = value;

            let index = reconciliation_index(&entry);
            if index < least_index {
                least_index = index.clone();
            }
            if index > greatest_index {
                greatest_index = index.clone();
            }
            Ok::<(), Infallible>(())
        };

        let mut filter = ClosureConsumer::new(filter);

        self.get_region(
            namespace_id,
            &AreaSlice::from_area(area_of_interest.area()),
            area_of_interest.max_count(),
            area_of_interest.max_size(),
            &mut filter,
        )
        .await
        .map_err(|StoreOrConsumerError::StoreError(err)| err)?;

        if greatest_index < least_index {
            return Ok(AreaSlice::from_area(area_of_interest.area()));
        }

        let interesting_range = match greatest_index.try_successor() {
            Some(index) => ReconciliationRange::new_closed(least_index, index),
            None => ReconciliationRange::new_open(least_index),
        };

        Ok(AreaSlice::new(
            area_of_interest.area().subspace().cloned(),
            area_of_interest.area().path().clone(),
            interesting_range,
        ))
    }
}

impl SplittableStore for MemoryStore {
    async fn split<C>(
        &mut self,
        namespace_id: &NamespaceId,
        area_slice: &AreaSlice,
        subslice_count: NonZeroU8,
        c: &mut C,
    ) -> Result<NonZeroU8, StoreOrConsumerError<Self::InternalError, C::Error>>
    where
        C: Consumer<Item = (AreaSlice, Fingerprint)>,
    {
        let mut entries = Vec::new();
        let Ok(()) = self
            .get_region(
                namespace_id,
                area_slice,
                u64::MAX,
                u64::MAX,
                &mut (&mut entries).into_consumer(),
            )
            .await;

        let entry_count = entries.len();

        entries.sort_by(reconciliation_cmp);

        let mut entries = entries.iter();

        let split_size = entry_count.div_ceil(usize::from(subslice_count.get()));
        let mut subslice_count = 1;

        let mut previous_index = area_slice.reconciliation_range().start().clone();

        let mut current_fingerprint = Fingerprint::neutral();
        let mut entries_in_subslice = 0;
        let mut done = false;

        loop {
            let (end, fingerprint_contribution) = match entries.next() {
                None => {
                    done = true;
                    (
                        area_slice.reconciliation_range().end().cloned(),
                        Fingerprint::neutral(),
                    )
                }
                Some(entry) => (Some(reconciliation_index(entry)), Fingerprint::new(entry)),
            };

            if done || entries_in_subslice == (split_size as u64) {
                // A namespace will never hold two reconciliation-equivalent entries, so constructing this range should always succeed.
                let range = ReconciliationRange::new(previous_index.clone(), end.clone());

                // Entries defining the limits of the range are drawn from this area slice, so this range must be able to satisfy
                // the normalisation conditions.
                let subslice = AreaSlice::new(
                    area_slice.subspace().cloned(),
                    area_slice.path().clone(),
                    range,
                );

                c.consume_item((subslice, current_fingerprint.clone()))
                    .await
                    .map_err(StoreOrConsumerError::ConsumerError)?;

                if let Some(index) = end {
                    previous_index = index;
                }

                if !done {
                    subslice_count += 1;
                }

                current_fingerprint = fingerprint_contribution;
                entries_in_subslice = 1;
            } else {
                current_fingerprint.combine_in_place(&fingerprint_contribution);
                entries_in_subslice += 1;
            }

            if done {
                break;
            }
        }

        Ok(NonZeroU8::new(subslice_count).expect("subslice_count is initialised to be at least 1"))
    }
}

#[derive(Debug)]
struct Store_ {
    namespaces: BTreeMap<NamespaceId, NamespaceStore>,
    bab_key_state: KeyState<OwnedNamespacedKey>,
}

impl Store_ {
    fn new() -> Self {
        Store_ {
            namespaces: BTreeMap::new(),
            bab_key_state: KeyState::new(),
        }
    }

    fn get_namespace_store(&self, namespace_id: &NamespaceId) -> Option<&NamespaceStore> {
        self.namespaces.get(namespace_id)
    }

    fn get_or_create_namespace_store(&mut self, namespace_id: &NamespaceId) -> &mut NamespaceStore {
        if !self.namespaces.contains_key(namespace_id) {
            let _ = self
                .namespaces
                .insert(namespace_id.clone(), NamespaceStore::new());
        }

        self.namespaces.get_mut(namespace_id).unwrap()
    }

    // fn will_be_pruned(&mut self, authorised_entry: &AuthorisedEntry) -> bool {
    //     let namespace_store = self.get_or_create_namespace_store(authorised_entry.namespace_id());

    //     let subspace_store =
    //         namespace_store.get_or_create_subspace_store(authorised_entry.subspace_id());

    //     // Is the inserted entry redundant? If so, return early.
    //     for (path, entry) in subspace_store.entries.iter() {
    //         if path.is_prefix_of(authorised_entry.path())
    //             && entry.is_newer_than(authorised_entry.entry())
    //         {
    //             return true;
    //         }
    //     }

    //     false
    // }

    fn do_insert_entry(
        &mut self,
        authorised_entry: AuthorisedEntry,
        prevent_pruning: bool,
        payload: SingleSliceStore<InMemoryBackend<OwnedNamespacedKey>>,
    ) -> NondestructiveInsert {
        let namespace_store = self.get_or_create_namespace_store(authorised_entry.namespace_id());

        let subspace_store =
            namespace_store.get_or_create_subspace_store(authorised_entry.subspace_id());

        // Is the inserted entry redundant? If so, return early.
        for (path, entry) in subspace_store.entries.iter() {
            if path.is_prefix_of(authorised_entry.path())
                && entry.is_newer_than(authorised_entry.entry())
            {
                return NondestructiveInsert::Outdated;
            }
        }

        if subspace_store.handle_insertion(&authorised_entry, prevent_pruning, true, payload) {
            NondestructiveInsert::Prevented
        } else {
            NondestructiveInsert::Success(authorised_entry)
        }
    }
}

#[derive(Debug)]
struct NamespaceStore {
    subspaces: BTreeMap<SubspaceId, SubspaceStore>,
}

impl NamespaceStore {
    fn new() -> Self {
        NamespaceStore {
            subspaces: BTreeMap::new(),
        }
    }

    fn get_subspace_store(&self, subspace_id: &SubspaceId) -> Option<&SubspaceStore> {
        self.subspaces.get(subspace_id)
    }

    fn get_or_create_subspace_store(&mut self, subspace_id: &SubspaceId) -> &mut SubspaceStore {
        if !self.subspaces.contains_key(subspace_id) {
            let _ = self
                .subspaces
                .insert(subspace_id.clone(), SubspaceStore::new());
        }

        self.subspaces.get_mut(subspace_id).unwrap()
    }
}

#[derive(Debug)]
struct SubspaceStore {
    entries: BTreeMap<Path, ControlEntry>,
}

impl SubspaceStore {
    fn new() -> Self {
        Self {
            entries: BTreeMap::new(),
        }
    }

    // Returns `true` if this would have pruned anything but the prevent_pruning flag was set.
    // Inserts the entry if `do_insert_if_necessary` is true, and insertion is allowed (i.e., pruning does not need to be prevented).
    fn handle_insertion(
        &mut self,
        new_entry: &AuthorisedEntry,
        prevent_pruning: bool,
        do_insert_if_necessary: bool,
        payload: SingleSliceStore<InMemoryBackend<OwnedNamespacedKey>>,
    ) -> bool {
        // Does the new entry replace others?
        let prune_these: Vec<_> = self
            .entries
            .iter()
            .filter_map(|(path, entry)| {
                if new_entry.path().is_prefix_of(path)
                    && entry.is_older_than_or_equal_to(new_entry.entry())
                {
                    Some(path.clone())
                } else {
                    None
                }
            })
            .collect();

        if prevent_pruning && !prune_these.is_empty() {
            true
        } else {
            for path_to_prune in prune_these {
                // A persistent store would also have to actively delete the Bab-based backing storage of the payload.
                self.entries.remove(&path_to_prune);
            }

            if do_insert_if_necessary {
                self.entries.insert(
                    new_entry.path().clone(),
                    ControlEntry {
                        authorisation_token: new_entry.authorisation_token().clone(),
                        payload,
                        payload_digest: new_entry.payload_digest().clone(),
                        payload_length: new_entry.payload_length(),
                        timestamp: new_entry.timestamp(),
                    },
                );
            }

            false
        }
    }
}

impl Clone for MemoryStore {
    fn clone(&self) -> Self {
        Self {
            rc: self.rc.clone(),
        }
    }
}

#[derive(Debug, Clone)]
struct ControlEntry {
    timestamp: Timestamp,
    payload_length: u64,
    payload_digest: PayloadDigest,
    authorisation_token: AuthorisationToken,
    payload: SingleSliceStore<InMemoryBackend<OwnedNamespacedKey>>,
}

impl ControlEntry {
    /// [newer than relation](https://willowprotocol.org/specs/data-model/index.html#entry_newer)
    fn is_newer_than(&self, entry: &Entry) -> bool {
        entry.timestamp() < self.timestamp
            || (entry.timestamp() == self.timestamp
                && *entry.payload_digest() < self.payload_digest)
            || (entry.timestamp() == self.timestamp
                && *entry.payload_digest() == self.payload_digest
                && entry.payload_length() < self.payload_length)
    }

    fn is_older_than_or_equal_to(&self, entry: &Entry) -> bool {
        entry.timestamp() > self.timestamp
            || (entry.timestamp() == self.timestamp
                && *entry.payload_digest() > self.payload_digest)
            || (entry.timestamp() == self.timestamp
                && *entry.payload_digest() == self.payload_digest
                && entry.payload_length() > self.payload_length)
    }
}

#[cfg(test)]
mod test {
    use ed25519_dalek::SigningKey;

    use ufotofu::producer::clone_from_slice;

    use crate::defaults::{
        DEFAULT_PAYLOAD_LENGTH, default_authorisation_token, default_authorised_entry,
        default_entry, default_namespace_id, default_payload_digest, default_subspace_id,
        default_subspace_secret,
    };

    use super::*;

    pub static FAMILY_SK: [u8; 32] = [10; 32];
    pub static FAMILY_PK: [u8; NAMESPACE_ID_WIDTH] = [
        67, 167, 46, 113, 68, 1, 118, 45, 246, 107, 104, 194, 109, 251, 223, 38, 130, 170, 236,
        159, 36, 116, 236, 164, 97, 62, 66, 74, 15, 186, 253, 60,
    ];

    pub static ALFIE_SK: [u8; 32] = [1; 32];
    pub static ALFIE_PK: [u8; SUBSPACE_ID_WIDTH] = [
        138, 136, 227, 221, 116, 9, 241, 149, 253, 82, 219, 45, 60, 186, 93, 114, 202, 103, 9, 191,
        29, 148, 18, 27, 243, 116, 136, 1, 180, 15, 111, 92,
    ];

    fn write_cap(
        namespace: &NamespaceId,
        namespace_secret: &NamespaceSecret,
        subspace_id: &SubspaceId,
    ) -> WriteCapability {
        if namespace.is_communal() {
            WriteCapability::new_communal(namespace.clone(), subspace_id.clone())
        } else {
            WriteCapability::new_owned(namespace_secret, subspace_id.clone())
        }
    }

    #[test]
    fn regression_test_001() {
        // Tests whether basic prefix pruning via a non-empty prefix works.
        pollster::block_on(async {
            let mut store = MemoryStore::new();

            let namespace_id = NamespaceId::from_bytes(&FAMILY_PK);
            let namespace_secret = NamespaceSecret::from(SigningKey::from_bytes(&FAMILY_SK));

            let subspace_id = SubspaceId::from_bytes(&ALFIE_PK);
            let subspace_secret = SubspaceSecret::from(SigningKey::from_bytes(&ALFIE_SK));

            let write_capability = write_cap(&namespace_id, &namespace_secret, &subspace_id);

            let path1 = path!("/a/b");
            let timestamp = 0;

            let payload = &[];
            let mut p = clone_from_slice(payload);

            // Add an entry, to be overwritten later.
            store
                .create_entry(
                    &namespace_id,
                    &subspace_id,
                    &path1,
                    timestamp.into(),
                    &mut p,
                    payload.len() as u64,
                    &write_capability,
                    &subspace_secret,
                )
                .await
                .unwrap();

            // The first entry is in the store.
            let len_of_payload_prefix = store
                .length_of_payload_prefix(
                    &namespace_id,
                    &(subspace_id.clone(), path1.clone()),
                    None,
                )
                .await;
            assert!(len_of_payload_prefix.is_ok());

            // Add a newer entry whose non-empty path prefixes the first path.
            let path2 = path!("/a");
            store
                .create_entry(
                    &namespace_id,
                    &subspace_id,
                    &path2,
                    (timestamp + 1).into(),
                    &mut p,
                    payload.len() as u64,
                    &write_capability,
                    &subspace_secret,
                )
                .await
                .unwrap();

            // The first entry is no longerin the store.
            let len_of_payload_prefix2 = store
                .length_of_payload_prefix(
                    &namespace_id,
                    &(subspace_id.clone(), path1.clone()),
                    None,
                )
                .await;
            assert!(matches!(
                len_of_payload_prefix2,
                Err(InternalOrNoSuchEntryError::NoSuchEntry)
            ));
        });
    }

    #[test]
    fn regression_test_002() {
        // Write to empty path at high timestamp, then again with a lower timestamp. Ensure that the first payload stays unaffected.
        pollster::block_on(async {
            let mut store = MemoryStore::new();
            let default_authed = default_authorised_entry();

            // Add an entry at the empty path, to be overwritten later.
            let later_authed = store
                .create_entry(
                    &default_namespace_id(),
                    &default_subspace_id(),
                    &Path::new(),
                    (1).into(),
                    &mut [].into_producer(),
                    DEFAULT_PAYLOAD_LENGTH,
                    default_authorisation_token().capability(),
                    &default_subspace_secret(),
                )
                .await
                .unwrap()
                .unwrap();

            store
                .forget_area(&default_namespace_id(), &Area::full())
                .await
                .unwrap();

            // Inserting entries with equal keys should return Ok(true) when inserted in timestamp-ascending order
            assert!(store.insert_entry(default_authed.clone()).await.unwrap());
            assert!(store.insert_entry(later_authed.clone()).await.unwrap());

            // Inserting entries with equal keys should return Ok(false) when inserted in timestamp-descending order
            assert!(!store.insert_entry(default_authed).await.unwrap());

            // Retrieving an entry should give the most recently inserted entry with that key.
            assert_eq!(
                store
                    .get_entry(
                        &default_namespace_id(),
                        &default_entry(),
                        Some(default_payload_digest())
                    )
                    .await
                    .unwrap(),
                Some(later_authed)
            );
        });
    }
}
