#![no_main]

use libfuzzer_sys::fuzz_target;

use ufotofu::IntoConsumer;
use willow_fuzz::store::*;
use willow_fuzz::test_parameters::TestNamespace::{Family, Project, Wiki};
use willow_fuzz::test_parameters::TestSubspace;
use willow25::prelude::*;
use willow25::storage::{PersistentStore, SummarisableStore};

use std::fs::{exists, remove_dir_all};

// Build a store from a random sequence of insert/forget operations, and a plausible AreaOfInterest.
// Then (for each namespace), check:
//  A)  That the AreaSlice returned by SummarisableStore::area_of_interest_to_area_slice includes a
//      subset of the entries in the associated Area, and that every entry included by the AreaOfInterest
//      appears in that subset,
//  B)  That SummarisableStore::count_entries returns a count matching the number of entries returned
//      by SummarisableStore::get_region,
//  C)  That SummarisableStore::fingerprint returns a Fingerprint equal to a fingerprint computed
//      "manually" over the set of entries returned from SummarisableStore::get_region, and
//  D)  That SummarisableStore::summarise returns a Summary agreeing with the values from checks C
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

        let area_slice = AreaSlice::from_area(interest.area());

        for namespace in [Family, Wiki, Project] {
            let interest_slice = store
                .area_of_interest_to_area_slice(&namespace.id(), &interest)
                .await
                .unwrap();

            complete_collection.clear();
            interesting_collection.clear();

            store
                .get_region(
                    &namespace.id(),
                    &interest_slice,
                    &mut (&mut interesting_collection).into_consumer(),
                )
                .await
                .unwrap();

            store
                .get_region(
                    &namespace.id(),
                    &area_slice,
                    &mut (&mut complete_collection).into_consumer(),
                )
                .await
                .unwrap();

            // Check A)
            for interesting in interesting_collection.iter() {
                assert!(complete_collection.contains(interesting))
            }

            complete_collection.sort_by(|a, b| a.cmp_recency(b).reverse());

            if interest.max_count() < u64::MAX || interest.max_size() < u64::MAX {
                let mut count = 0u64;
                let mut size = 0u64;
                complete_collection.retain(|entry| {
                    count = count.saturating_add(1);
                    size = size.saturating_add(entry.payload_length());
                    (count <= interest.max_count()) && (size <= interest.max_size())
                });
            }

            for interesting in complete_collection.iter() {
                assert!(interesting_collection.contains(interesting))
            }

            // Check B)
            let interesting_count = interesting_collection.len() as u64;
            let count_from_store = store
                .count_entries(&namespace.id(), &area_slice)
                .await
                .unwrap();

            assert_eq!(count_from_store, interesting_count);

            // Check C)
            let manual_fingerprint = Fingerprint::from_entries(interesting_collection.iter());
            let fingerprint_from_store = store
                .fingerprint(&namespace.id(), &area_slice)
                .await
                .unwrap();

            assert_eq!(manual_fingerprint, fingerprint_from_store);

            // Check D)
            let summary_from_store = store
                .summarise(&namespace.id(), &AreaSlice::from_area(interest.area()))
                .await
                .unwrap();

            assert_eq!(summary_from_store.fingerprint(), &manual_fingerprint);

            assert_eq!(summary_from_store.count(), interesting_count);
        }
    })
});
