use std::convert::Infallible;

use crate::{
    authorisation::PossiblyAuthorisedEntry,
    prelude::*,
    storage::store::{CreateEntryError, NondestructiveInsert},
};
use bytes::{Bytes, BytesMut};
use frugal_async::Mutex;
use std::{collections::BTreeMap, rc::Rc};
use ufotofu::{prelude::*, producer::clone_from_owned_slice};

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

    async fn create_entry_impl<Data, P>(
        &mut self,
        data: &Data,
        mut payload_producer: P,
        payload_length: u64,
        ingredients: &crate::authorisation::McIngredients,
        nondestructive: bool,
    ) -> Result<NondestructiveInsert, CreateEntryError<Infallible, P::Error>>
    where
        Data: ?Sized + Namespaced + Coordinatelike,
        P: BulkProducer<Item = u8, Final = ()>,
    {
        let mut payload = BytesMut::with_capacity(payload_length as usize);

        let payload = loop {
            match payload_producer
                .expose_items_sync(|items| {
                    payload.extend_from_slice(items);
                    (items.len(), ())
                })
                .await
            {
                Ok(Left(())) => {}
                Ok(Right(())) => {
                    if payload.len() as u64 == payload_length {
                        break payload.freeze();
                    } else {
                        return Err(CreateEntryError::IncorrectPayloadLength);
                    }
                }
                Err(err) => return Err(CreateEntryError::ProducerError(err)),
            }
        };

        let entry: Entry = Entry::builder()
            .namespace_id(data.wdm_namespace_id().clone())
            .subspace_id(data.wdm_subspace_id().clone())
            .path(data.path().clone())
            .timestamp(data.wdm_timestamp())
            .payload(&payload)
            .build()
            .unwrap();

        let entry = entry
            .into_authorised_entry(ingredients.capability(), ingredients.keypair())
            .map_err(CreateEntryError::AuthorisationTokenError)?;

        let mut store = self.rc.write().await;

        Ok(store.do_insert_entry(entry, nondestructive, Some(payload)))
    }
}

impl Default for MemoryStore {
    fn default() -> Self {
        Self::new()
    }
}

impl crate::storage::store::Store for MemoryStore {
    type InternalError = Infallible;

    async fn create_entry<Data, P>(
        &mut self,
        data: &Data,
        payload_producer: P,
        payload_length: u64,
        ingredients: &crate::authorisation::McIngredients,
    ) -> Result<
        Option<AuthorisedEntry>,
        super::store::CreateEntryError<<Self as super::store::Store>::InternalError, P::Error>,
    >
    where
        Data: ?Sized + Namespaced + Coordinatelike,
        P: ufotofu::BulkProducer<Item = u8, Final = ()>,
    {
        match self
            .create_entry_impl(data, payload_producer, payload_length, ingredients, false)
            .await?
        {
            NondestructiveInsert::Success(yay) => Ok(Some(yay)),
            NondestructiveInsert::Outdated => Ok(None),
            NondestructiveInsert::Prevented => unreachable!(),
        }
    }

    async fn create_entry_nondestructive<Data, P, H>(
        &mut self,
        data: &Data,
        payload_producer: P,
        payload_length: u64,
        ingredients: &crate::authorisation::McIngredients,
    ) -> Result<
        super::store::NondestructiveInsert,
        super::store::CreateEntryError<<Self as super::store::Store>::InternalError, P::Error>,
    >
    where
        Data: ?Sized + Namespaced + Coordinatelike,
        P: ufotofu::BulkProducer<Item = u8, Final = ()>,
    {
        self.create_entry_impl(data, payload_producer, payload_length, ingredients, true)
            .await
    }

    async fn insert_entry(
        &mut self,
        entry: AuthorisedEntry,
    ) -> Result<bool, <Self as super::store::Store>::InternalError> {
        let mut store = self.rc.write().await;

        match store.do_insert_entry(entry, false, None) {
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
    ) -> Result<bool, <Self as super::store::Store>::InternalError>
    where
        K: Keylike,
    {
        let mut store = self.rc.write().await;

        let namespace_store = store.get_or_create_namespace_store(namespace_id);

        let subspace_store = namespace_store.get_or_create_subspace_store(key.wdm_subspace_id());

        let found = subspace_store.entries.get(key.path());

        match found {
            None => Ok(false),
            Some(entry) => {
                if let Some(expected) = expected_digest
                    && entry.payload_digest != expected
                {}

                Ok(subspace_store.entries.remove(key.path()).is_some())
            }
        }
    }

    async fn forget_area(
        &mut self,
        namespace_id: &NamespaceId,
        area: &Area,
    ) -> Result<(), <Self as super::store::Store>::InternalError> {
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
    ) -> Result<(), <Self as super::store::Store>::InternalError> {
        let mut store = self.rc.write().await;

        store.namespaces.remove(namespace_id);

        Ok(())
    }

    async fn get_entry<K, Slice>(
        &mut self,
        namespace_id: &NamespaceId,
        key: &K,
        expected_digest: Option<PayloadDigest>,
        payload_slice: &Slice,
    ) -> Result<
        Option<(
            AuthorisedEntry,
            impl ufotofu::BulkProducer<
                Item = u8,
                Final = (),
                Error = super::store::PayloadProducerError<
                    <Self as super::store::Store>::InternalError,
                >,
            >,
        )>,
        <Self as super::store::Store>::InternalError,
    >
    where
        K: Keylike,
        Slice: std::ops::RangeBounds<u64>,
    {
        let mut store = self.rc.write().await;

        let namespace_store = store.get_or_create_namespace_store(namespace_id);

        let subspace_store = namespace_store.get_or_create_subspace_store(key.wdm_subspace_id());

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
                    .subspace_id(key.wdm_subspace_id().clone())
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

                Ok(Some((
                    authed,
                    clone_from_owned_slice(found.payload.slice((
                        payload_slice.start_bound().map(|start| *start as usize),
                        payload_slice.end_bound().map(|end| *end as usize),
                    )))
                    .to_map_error(|_| unreachable!()),
                )))
            }
        }
    }

    async fn get_area(
        &mut self,
        namespace_id: NamespaceId,
        area: Area,
    ) -> impl ufotofu::Producer<
        Item = AuthorisedEntry,
        Final = (),
        Error = <Self as super::store::Store>::InternalError,
    > {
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

    async fn flush(&mut self) -> Result<(), <Self as super::store::Store>::InternalError> {
        Ok(())
    }
}

#[derive(Debug)]
struct Store_ {
    namespaces: BTreeMap<NamespaceId, NamespaceStore>,
}

impl Store_ {
    fn new() -> Self {
        Store_ {
            namespaces: BTreeMap::new(),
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

    fn do_insert_entry(
        &mut self,
        authorised_entry: AuthorisedEntry,
        prevent_pruning: bool,
        payload: Option<Bytes>,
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
        payload: Option<Bytes>,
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
                self.entries.remove(&path_to_prune);
            }

            if do_insert_if_necessary {
                self.entries.insert(
                    new_entry.path().clone(),
                    ControlEntry {
                        authorisation_token: new_entry.authorisation_token().clone(),
                        payload: payload.unwrap_or_default(),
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

#[derive(Debug, Clone)]
struct ControlEntry {
    timestamp: Timestamp,
    payload_length: u64,
    payload_digest: PayloadDigest,
    authorisation_token: AuthorisationToken,
    payload: Bytes,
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
