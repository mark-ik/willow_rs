use crate::prelude::*;
use crate::storage::GetPayloadSliceError::{self, NoSuchEntry};
use crate::storage::{
    Store,
    StoreOrConsumerError::{self, StoreError},
};
use alloc::collections::BTreeMap;
use core::convert::Infallible;
use ufotofu::consumer::compat::fn_mut::ClosureConsumer;
use ufotofu::prelude::*;

pub trait SummarisableStore: Store {
    async fn get_region<R: Reconcilable, C>(
        &mut self,
        namespace_id: &NamespaceId,
        region: &R,
        max_count: NonZeroU64,
        max_size: u64,
        c: &mut C,
    ) -> Result<(), StoreOrConsumerError<Self::InternalError, C::Error>>
    where
        C: Consumer<Item = LengthyAuthorisedEntry>,
    {
        let max_count = max_count.get();

        let mut ordered = BTreeMap::new();

        let insert = async |value: Either<AuthorisedEntry, Infallible>| {
            let Left(entry) = value;
            ordered.insert(
                (
                    entry.timestamp(),
                    entry.path().clone(),
                    entry.subspace_id().clone(),
                ),
                entry.clone(),
            );
            Ok::<(), Infallible>(())
        };

        let mut inserter = ClosureConsumer::new(insert);

        let area_slice = region.as_area_slice();

        self.get_area(namespace_id, &area_slice.enclosing_area(), &mut inserter)
            .await
            .map_err(|StoreError(err)| StoreError(err))?;

        let reconciliation_range = area_slice.reconciliation_range();

        if let Some(end) = reconciliation_range.end() {
            ordered.split_off(end);
        }
        ordered = ordered.split_off(reconciliation_range.start());

        let mut total_count = 0;
        let mut total_size = 0;

        // TODO: We really just want this consumer for its side-effects. Do we want (something like) a `Void<T>: BulkConsumer<Item=T>`?
        let mut stored_payload = Vec::new();

        for entry in ordered.into_values().rev() {
            total_count += 1;
            total_size += entry.payload_length();
            if total_count > max_count || total_size > max_size {
                break;
            }

            match self
                .get_payload_slice(
                    namespace_id,
                    &entry,
                    // We have to specify the digest here, in case
                    Some(entry.payload_digest().to_owned()),
                    0,
                    u64::MAX,
                    &mut (&mut stored_payload).into_consumer(),
                )
                .await
            {
                Ok(available) => c
                    .consume_item(LengthyAuthorisedEntry::new(entry, available))
                    .await
                    .map_err(StoreOrConsumerError::ConsumerError)?,
                Err(GetPayloadSliceError::StoreError(err)) => return Err(StoreError(err)),
                Err(NoSuchEntry) => { /* This implies a store modification, which... I don't think is a problem here? */
                }
            }
            stored_payload.clear();
        }

        Ok(())
    }

    async fn fingerprint<T: Reconcilable>(
        &mut self,
        namespace_id: &NamespaceId,
        region: &T,
        max_count: NonZeroU64,
        max_size: u64,
    ) -> Result<Fingerprint, Self::InternalError> {
        let mut fingerprint = Fingerprint::neutral();

        let accumulate = async |value: Either<LengthyAuthorisedEntry, Infallible>| {
            let Left(entry) = value;

            fingerprint = Fingerprint::new(&entry).await.combine(&fingerprint);
            Ok::<(), Infallible>(())
        };

        let mut accumulator = ClosureConsumer::new(accumulate);

        self.get_region(namespace_id, region, max_count, max_size, &mut accumulator)
            .await
            .map_err(|StoreError(err)| err)?;

        Ok(fingerprint)
    }

    async fn count_entries<T: Reconcilable>(
        &mut self,
        namespace_id: &NamespaceId,
        region: &T,
        max_count: NonZeroU64,
        max_size: u64,
    ) -> Result<usize, Self::InternalError> {
        let mut count = 0;

        let accumulate = async |_value: Either<LengthyAuthorisedEntry, Infallible>| {
            count += 1;
            Ok::<(), Infallible>(())
        };

        let mut accumulator = ClosureConsumer::new(accumulate);

        self.get_region(namespace_id, region, max_count, max_size, &mut accumulator)
            .await
            .map_err(|StoreError(err)| err)?;

        Ok(count)
    }

    async fn summarise<T: Reconcilable>(
        &mut self,
        namespace_id: &NamespaceId,
        region: &T,
        max_count: NonZeroU64,
        max_size: u64,
    ) -> Result<Summary, Self::InternalError> {
        let mut summary = Summary::neutral();

        let accumulate = async |value: Either<LengthyAuthorisedEntry, Infallible>| {
            let Left(entry) = value;
            summary = Summary::new(&entry).await.combine(&summary);
            Ok::<(), Infallible>(())
        };

        let mut accumulator = ClosureConsumer::new(accumulate);

        self.get_region(namespace_id, region, max_count, max_size, &mut accumulator)
            .await
            .map_err(|StoreError(err)| err)?;

        Ok(summary)
    }
}
