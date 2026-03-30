use std::convert::Infallible;

use crate::{
    authorisation::PossiblyAuthorisedEntry,
    prelude::*,
    storage::{
        AppendToPayloadPrefixError, GetPayloadSliceError, GetVerifiableStreamError,
        InsertEntryErrorWithPayload, PayloadPrefixStore, PrefixStreamResumptionInfo, Store,
        StoreOrConsumerError,
        store::{CreateEntryError, NondestructiveInsert},
    },
};
use bab_rs::{
    CHUNK_SIZE,
    generic::storage::{
        backend_memory::{InMemoryBackend, KeyState},
        storage_backend::{InitialiseBackendError, WriteToConsumerError},
        units::*,
        verifiable_streaming::{
            EmitSliceStreamError, IngestSliceStreamError, SliceStreamingOptions,
        },
    },
    storage::SingleSliceStore,
};
use frugal_async::Mutex;
use std::{collections::BTreeMap, rc::Rc};
use ufotofu::prelude::*;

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
    rc: Rc<Mutex<Store_>>,
}

impl MemoryStore {
    /// Creates a new, empty Willow store.
    pub fn new() -> Self {
        MemoryStore {
            rc: Rc::new(Mutex::new(Store_::new())),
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
    ) -> Result<NondestructiveInsert, CreateEntryError<Infallible, P::Error>>
    where
        P: BulkProducer<Item = u8, Final = ()>,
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
        .map_err(
            |err: InitialiseBackendError<_, (), <P as Producer>::Error>| match err {
                InitialiseBackendError::StorageError(_infallible) => {
                    unreachable!("in-memory backend is infallible")
                }
                InitialiseBackendError::InsufficientNumberOfBytesError(err) => match err.reason {
                    Ok(_fin) => CreateEntryError::IncorrectPayloadLength,
                    Err(err) => CreateEntryError::ProducerError(err),
                },
            },
        )?;

        let entry: Entry = Entry::builder()
            .namespace_id(data.wdm_namespace_id().clone())
            .subspace_id(data.subspace_id().clone())
            .path(data.path().clone())
            .timestamp(data.wdm_timestamp())
            .payload_digest(PayloadDigest(digest.into()))
            .payload_length(payload_store.metadata().slice_length())
            .build()
            .unwrap();

        let entry = entry
            .into_authorised_entry(write_capability, secret)
            .map_err(|_| CreateEntryError::AuthorisationTokenError)?;

        Ok(store.do_insert_entry(entry, nondestructive, payload_store))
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
    ) -> Result<
        Option<AuthorisedEntry>,
        super::store::CreateEntryError<Self::InternalError, P::Error>,
    >
    where
        P: ufotofu::BulkProducer<Item = u8, Final = ()>,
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
    ) -> Result<
        super::store::NondestructiveInsert,
        super::store::CreateEntryError<Self::InternalError, P::Error>,
    >
    where
        P: ufotofu::BulkProducer<Item = u8, Final = ()>,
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

    async fn insert_entry_with_payload<P>(
        &mut self,
        entry: AuthorisedEntry,
        payload_producer: &mut P,
        payload_length: u64,
    ) -> Result<bool, InsertEntryErrorWithPayload<Self::InternalError, P::Error>>
    where
        P: BulkProducer<Item = u8, Final = ()>,
    {
        let mut store = self.rc.write().await;

        if store.will_be_pruned(&entry) {
            return Ok(false);
        }

        let owned_key = OwnedNamespacedKey {
            namespace_id: entry.namespace_id().clone(),
            subspace_id: entry.subspace_id().clone(),
            path: entry.path().clone(),
        };

        let (payload_store, digest) = SingleSliceStore::create_and_initialise(
            &mut store.bab_key_state,
            owned_key,
            payload_length,
            payload_producer,
        )
        .await
        .map_err(
            |err: InitialiseBackendError<_, (), <P as Producer>::Error>| match err {
                InitialiseBackendError::StorageError(_infallible) => {
                    unreachable!("in-memory backend is infallible")
                }
                InitialiseBackendError::InsufficientNumberOfBytesError(err) => match err.reason {
                    Ok(_fin) => InsertEntryErrorWithPayload::IncorrectPayloadLength,
                    Err(err) => InsertEntryErrorWithPayload::ProducerError(err),
                },
            },
        )?;

        if &PayloadDigest(digest.into()) != entry.payload_digest() {
            return Err(InsertEntryErrorWithPayload::IncorrectPayloadDigest);
        }

        match store.do_insert_entry(entry, false, payload_store) {
            NondestructiveInsert::Success(_) => Ok(true),
            NondestructiveInsert::Outdated => Ok(false),
            NondestructiveInsert::Prevented => unreachable!(),
        }
    }

    async fn insert_entry(&mut self, entry: AuthorisedEntry) -> Result<bool, Self::InternalError> {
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
                .map_err(|_infallible| unreachable!())?;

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
                .expect("cannot fail when expected_digest is None");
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
        let mut store = self.rc.write().await;

        let namespace_store = store.get_or_create_namespace_store(namespace_id);

        let subspace_store = namespace_store.get_or_create_subspace_store(key.subspace_id());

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
                    .build()
                    .unwrap();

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
                    .build()
                    .unwrap();

                // SAFETY: we checked authorisation upon insertion.
                let authed = unsafe {
                    PossiblyAuthorisedEntry::new(entry, found.authorisation_token.clone())
                        .into_authorised_entry_unchecked()
                };

                // Here we diverge from `get_entry`, to write the payload into `c`.
                let bytecount = found
                    .payload
                    .get_data(c, payload_slice_start, payload_slice_length)
                    .await
                    .map_err(|err| match err {
                        WriteToConsumerError::StorageError(_infallible) => unreachable!(),
                        WriteToConsumerError::ConsumerError(err) => {
                            StoreOrConsumerError::ConsumerError(err)
                        }
                    })?;
                // Guess that was a rather short divergence.

                Ok(Some((authed, bytecount)))
            }
        }
    }

    async fn get_area(
        &mut self,
        namespace_id: NamespaceId,
        area: Area,
    ) -> impl ufotofu::Producer<Item = AuthorisedEntry, Final = (), Error = Self::InternalError>
    {
        let entries_to_produce = {
            let mut store = self.rc.write().await;

            let namespace_store = store.get_or_create_namespace_store(&namespace_id);

            // Here we collect all entries we need to produce.
            let mut entries_to_produce = vec![];

            match area.subspace() {
                Some(subspace_id) => {
                    // Collect entries to produce for a single-subspace area.
                    let subspace_store = namespace_store.get_or_create_subspace_store(subspace_id);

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
                                .build()
                                .unwrap();

                            // SAFETY: we checked authorisation upon insertion.
                            let authed = unsafe {
                                PossiblyAuthorisedEntry::new(
                                    new_entry,
                                    entry.authorisation_token.clone(),
                                )
                                .into_authorised_entry_unchecked()
                            };

                            entries_to_produce.push(authed);
                        }
                    }
                }
                None => {
                    // Collect entries to produce for an all-subspaces area.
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
                                    .build()
                                    .unwrap();

                                // SAFETY: we checked authorisation upon insertion.
                                let authed = unsafe {
                                    PossiblyAuthorisedEntry::new(
                                        new_entry,
                                        entry.authorisation_token.clone(),
                                    )
                                    .into_authorised_entry_unchecked()
                                };

                                entries_to_produce.push(authed);
                            }
                        }
                    }
                }
            }

            entries_to_produce
        };

        entries_to_produce
            .into_producer()
            .to_map_error(|_| unreachable!())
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
        c: &mut C,
        start: ByteIndex,
        length: ByteCount,
    ) -> Result<u64, GetPayloadSliceError<Self::InternalError, C::Error>>
    where
        K: Keylike,
        C: BulkConsumer<Item = u8>,
    {
        let mut store = self.rc.write().await;

        let namespace_store = store.get_or_create_namespace_store(namespace_id);

        let subspace_store = namespace_store.get_or_create_subspace_store(key.subspace_id());

        match subspace_store.entries.get_mut(key.path()) {
            None => {
                return Err(GetPayloadSliceError::NoSuchEntry);
            }
            Some(found) => {
                if let Some(expected) = expected_digest
                    && found.payload_digest != expected
                {
                    return Err(GetPayloadSliceError::NoSuchEntry);
                }

                let amount_written =
                    found
                        .payload
                        .get_data(c, start, length)
                        .await
                        .map_err(|err| match err {
                            WriteToConsumerError::ConsumerError(err) => {
                                GetPayloadSliceError::ConsumerError(err)
                            }
                            WriteToConsumerError::StorageError(_infallible) => unreachable!(),
                        })?;

                return Ok(amount_written);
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
        P: BulkProducer<Item = u8, Final = ()>,
    {
        let mut store = self.rc.write().await;

        let namespace_store = store.get_or_create_namespace_store(namespace_id);

        let subspace_store = namespace_store.get_or_create_subspace_store(key.subspace_id());

        match subspace_store.entries.get_mut(key.path()) {
            None => {
                return Err(AppendToPayloadPrefixError::NoSuchEntry);
            }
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
                            storage_error: _infallible,
                            ..
                        } => {
                            unreachable!()
                        }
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
    ) -> Result<Option<ByteCount>, Self::InternalError>
    where
        K: Keylike,
    {
        let mut store = self.rc.write().await;

        let namespace_store = store.get_or_create_namespace_store(namespace_id);

        let subspace_store = namespace_store.get_or_create_subspace_store(key.subspace_id());

        match subspace_store.entries.get_mut(key.path()) {
            None => {
                return Ok(None);
            }
            Some(found) => {
                if let Some(expected) = expected_digest
                    && found.payload_digest != expected
                {
                    return Ok(None);
                }

                match found.payload.metadata().slice_stream_resumption_info() {
                    None => Ok(Some(found.payload_length)),
                    Some(info) => return Ok(Some(info.start_chunk * CHUNK_SIZE as u64)),
                }
            }
        }
    }

    async fn prefix_stream_resumption_info<K>(
        &mut self,
        namespace_id: &NamespaceId,
        key: &K,
        expected_digest: Option<PayloadDigest>,
    ) -> Result<PrefixStreamResumptionInfo, Self::InternalError>
    where
        K: Keylike,
    {
        let mut store = self.rc.write().await;

        let namespace_store = store.get_or_create_namespace_store(namespace_id);

        let subspace_store = namespace_store.get_or_create_subspace_store(key.subspace_id());

        match subspace_store.entries.get_mut(key.path()) {
            None => {
                return Ok(PrefixStreamResumptionInfo::NoSuchEntry);
            }
            Some(found) => {
                if let Some(expected) = expected_digest
                    && found.payload_digest != expected
                {
                    return Ok(PrefixStreamResumptionInfo::NoSuchEntry);
                }

                match found.payload.metadata().slice_stream_resumption_info() {
                    None => Ok(PrefixStreamResumptionInfo::FullPayloadStored),
                    Some(info) => Ok(PrefixStreamResumptionInfo::Info(info)),
                }
            }
        }
    }

    async fn get_verifiable_stream<K, C>(
        &mut self,
        namespace_id: &NamespaceId,
        key: &K,
        expected_digest: Option<PayloadDigest>,
        c: &mut C,
        start: ChunkIndex,
        length: ChunkCount,
        stream_options: SliceStreamingOptions,
    ) -> Result<ByteCount, GetVerifiableStreamError<C::Error, Self::InternalError>>
    where
        K: Keylike,
        C: BulkConsumer<Item = u8>,
    {
        let mut store = self.rc.write().await;

        let namespace_store = store.get_or_create_namespace_store(namespace_id);

        let subspace_store = namespace_store.get_or_create_subspace_store(key.subspace_id());

        match subspace_store.entries.get_mut(key.path()) {
            None => {
                return Err(GetVerifiableStreamError::NoSuchEntry);
            }
            Some(found) => {
                if let Some(expected) = expected_digest
                    && found.payload_digest != expected
                {
                    return Err(GetVerifiableStreamError::NoSuchEntry);
                }

                let bytecount = found
                    .payload
                    .get_verifiable_stream(c, start, length, stream_options)
                    .await
                    .map_err(|err| match err {
                        EmitSliceStreamError::ConsumerError(err) => {
                            GetVerifiableStreamError::ConsumerError(err)
                        }
                        EmitSliceStreamError::StorageBackendError(_infallible) => unreachable!(),
                    })?;

                Ok(bytecount)
            }
        }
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

    fn get_or_create_namespace_store(&mut self, namespace_id: &NamespaceId) -> &mut NamespaceStore {
        if !self.namespaces.contains_key(namespace_id) {
            let _ = self
                .namespaces
                .insert(namespace_id.clone(), NamespaceStore::new());
        }

        self.namespaces.get_mut(namespace_id).unwrap()
    }

    //
    fn will_be_pruned(&mut self, authorised_entry: &AuthorisedEntry) -> bool {
        let namespace_store = self.get_or_create_namespace_store(authorised_entry.namespace_id());

        let subspace_store =
            namespace_store.get_or_create_subspace_store(authorised_entry.subspace_id());

        // Is the inserted entry redundant? If so, return early.
        for (path, entry) in subspace_store.entries.iter() {
            if path.is_prefix_of(authorised_entry.path())
                && entry.is_newer_than(authorised_entry.entry())
            {
                return true;
            }
        }

        false
    }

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
                if new_entry.path().is_prefix_of(path) && !entry.is_newer_than(new_entry.entry()) {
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
                        payload: payload,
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
}
