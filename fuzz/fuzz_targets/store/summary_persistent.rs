#![no_main]

use libfuzzer_sys::fuzz_target;

use ufotofu::{IntoConsumer, IntoProducer};
use willow_fuzz::store::*;
use willow_fuzz::test_parameters::TestNamespace::{Family, Project, Wiki};
use willow_fuzz::test_parameters::{TestSubspace, write_cap};
use willow25::prelude::*;
use willow25::storage::{PersistentStore, SummarisableStore};

use std::fs::{exists, remove_dir_all};

// Build a store from a random sequence of insert/forget operations, and a plausible AreaOfInterest.
// Then (for each namespace), check:
//  A)  That SummarisableStore::get_region provides no more than max_count entries, with a combined
//      payload_length of no more than max_size,
//  B)  That SummarisableStore::get_region satisfies satisfies the size and count restraints using
//      the most recent entries in the area,
//  C)  That SummarisableStore::count_entries returns a count matching the number of entries returned
//      by SummarisableStore::get_region,
//  D)  That SummarisableStore::fingerprint returns a Fingerprint equal to a fingerprint computed
//      "manually" over the set of entries returned from SummarisableStore::get_region
//  E)  That SummarisableStore::summarise returns a Summary agreeing with the values from checks C
//      and D.

fuzz_target!(|data: (
    Vec<StoreOp>,
    Option<TestSubspace>,
    Path,
    TimeRange,
    u64,
    u64
)| {
    if exists("./fuzz_store/").unwrap() {
        remove_dir_all("./fuzz_store/").unwrap();
    }

    let (mut ops, subspace, path, times, count, size) = data;

    let interest = AreaOfInterest::new(
        Area::new(subspace.map(|s| s.id()), path, times),
        count,
        size,
    );

    let max_ops = 4096;
    filter_ops(&mut ops, max_ops);

    pollster::block_on(async {
        let mut store = PersistentStore::new("./fuzz_store/").await.unwrap();
        build_store(ops, &mut store).await;

        let mut interesting_collection = Vec::with_capacity(4096);
        let mut complete_collection = Vec::with_capacity(4096);

        let area_slice = AreaSlice::new_from_area(interest.area());

        for namespace in [Family, Wiki, Project] {
            complete_collection.clear();
            interesting_collection.clear();

            let _ = store
                .get_region(
                    &namespace.id(),
                    &area_slice,
                    interest.max_count(),
                    interest.max_size(),
                    &mut (&mut interesting_collection).into_consumer(),
                )
                .await;

            let _ = store
                .get_region(
                    &namespace.id(),
                    &area_slice,
                    u64::MAX,
                    u64::MAX,
                    &mut (&mut complete_collection).into_consumer(),
                )
                .await;

            // Check A)
            let interesting_count = interesting_collection.len() as u64;
            assert!(interesting_count <= interest.max_count());
            assert!(interesting_count <= complete_collection.len() as u64);

            let interesting_size = interesting_collection
                .iter()
                .fold(0u64, |size, entry| size + entry.payload_length());
            assert!(interesting_size <= interest.max_size());

            // Check B)
            complete_collection.sort_by(|a, b| a.cmp_recency(b).reverse());
            complete_collection.truncate(interesting_collection.len());

            for interesting in interesting_collection.iter() {
                assert!(complete_collection.contains(interesting))
            }

            // Check C)
            let count_from_store = store
                .count_entries(
                    &namespace.id(),
                    &area_slice,
                    interest.max_count(),
                    interest.max_size(),
                )
                .await
                .unwrap();

            assert_eq!(count_from_store, interesting_count);

            // Check D)
            let manual_fingerprint =
                Fingerprint::from_iterator(interesting_collection.iter()).await;
            let fingerprint_from_store = store
                .fingerprint(
                    &namespace.id(),
                    &area_slice,
                    interest.max_count(),
                    interest.max_size(),
                )
                .await
                .unwrap();

            assert_eq!(manual_fingerprint, fingerprint_from_store);

            // Check E)
            let summary_from_store = store
                .summarise(
                    &namespace.id(),
                    &AreaSlice::new_from_area(interest.area()),
                    interest.max_count(),
                    interest.max_size(),
                )
                .await
                .unwrap();

            assert_eq!(summary_from_store.fingerprint(), &manual_fingerprint);

            assert_eq!(summary_from_store.count(), interesting_count);
        }
    })
});

fn filter_ops(ops: &mut Vec<StoreOp>, keep_at_most: usize) {
    ops.retain(|op| {
        matches!(
            op,
            StoreOp::CreateEntry { .. }
                | StoreOp::InsertEntry { .. }
                | StoreOp::ForgetEntry { .. }
                | StoreOp::ForgetArea { .. }
                | StoreOp::ForgetNamespace { .. }
                | StoreOp::Flush
        )
    });
    ops.truncate(keep_at_most);
}

async fn build_store<I: IntoIterator<Item = StoreOp>, S: Store>(ops: I, store: &mut S) {
    for op in ops {
        match op {
            // TODO: Add an `async StoreOp::do<S: Store>(&self, &mut S)` method
            StoreOp::CreateEntry {
                namespace,
                subspace,
                path,
                timestamp,
                payload,
                nondestructive,
            } => {
                let write_capability = write_cap(&namespace, &subspace.id());
                let secret = subspace.secret();
                let payload_length = payload.len();
                let namespace_id = namespace.id();
                let subspace_id = subspace.id();
                let mut payload_producer = payload.data().into_producer();

                if nondestructive {
                    let _ = store
                        .create_entry_nondestructive(
                            &namespace_id,
                            &subspace_id,
                            &path,
                            timestamp,
                            &mut payload_producer,
                            payload_length,
                            &write_capability,
                            &secret,
                        )
                        .await;
                } else {
                    let _ = store
                        .create_entry(
                            &namespace.id(),
                            &subspace.id(),
                            &path,
                            timestamp,
                            &mut payload_producer,
                            payload_length,
                            &write_capability,
                            &secret,
                        )
                        .await;
                }
            }
            StoreOp::InsertEntry {
                namespace,
                subspace,
                path,
                timestamp,
                payload,
            } => {
                let namespace_id = namespace.id();

                let subspace_id = subspace.id();

                let payload_length = payload.len();
                let payload_digest = payload.digest();

                let entry: Entry = Entry::builder()
                    .namespace_id(namespace_id.clone())
                    .subspace_id(subspace_id.clone())
                    .path(path.clone())
                    .timestamp(timestamp)
                    .payload_digest(payload_digest)
                    .payload_length(payload_length)
                    .build();

                let write_capability = write_cap(&namespace, &subspace_id);
                let subspace_secret = subspace.secret();

                let entry = entry
                    .into_authorised_entry(&write_capability, &subspace_secret)
                    .unwrap();

                let _ = store.insert_entry(entry).await;
            }
            StoreOp::ForgetEntry {
                namespace,
                subspace,
                path,
                payload,
            } => {
                let _ = store
                    .forget_entry(
                        &namespace.id(),
                        &(subspace.id(), path),
                        payload.map(|p| p.digest()),
                    )
                    .await;
            }
            StoreOp::ForgetArea { namespace, area } => {
                let _ = store.forget_area(&namespace.id(), &area).await;
            }
            StoreOp::ForgetNamespace { namespace } => {
                let _ = store.forget_namespace(&namespace.id()).await;
            }
            StoreOp::Flush => {
                let _ = store.flush().await;
            }
            _ => {}
        }
    }
}
