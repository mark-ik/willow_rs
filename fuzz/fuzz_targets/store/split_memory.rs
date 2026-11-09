#![no_main]

use std::num::NonZeroU8;

use libfuzzer_sys::fuzz_target;

use ufotofu::IntoConsumer;
use willow_fuzz::store::*;
use willow_fuzz::test_parameters::TestNamespace::{Family, Project, Wiki};
use willow_fuzz::test_parameters::TestSubspace;
use willow25::prelude::*;
use willow25::storage::{MemoryStore, SplittableStore};

// Build a store from a random sequence of insert/forget operations. Additionally construct both a
// plausible Entry and a plausible AreaSlice.
// Then (for each namespace), check:
//  A   That SplittableStore::split correctly returns the number of subslices created,
//  B)  That SplittableStore::split provides subslices such that the associated entry count and
//      size limits totalling no more than those passed to the split, and
//  C)  That SplittableStore::split returns subslices which exactly cover the inclusions of the
//      AreaSlice that was split (that is, if the parent AreaSlice includes an Entry, then
//      exactly one subslice from the split also contains it, else no subslice does).

fuzz_target!(|data: (
    // Operations to build the store
    Vec<StoreOp>,
    // AreaSlice to be split
    Option<TestSubspace>,
    Path,
    ReconciliationRange,
    u64,
    u64,
    // Number of subslices to split into
    NonZeroU8,
    // Test entry to check inclusion properties
    TestSubspace,
    Path,
    Timestamp,
)| {
    let (
        mut ops,
        slice_subspace,
        slice_path,
        slice_range,
        slice_count,
        slice_size,
        target_split_count,
        coordinate_subspace,
        coordinate_path,
        coordinate_timestamp,
    ) = data;

    let Ok(area_slice) =
        AreaSlice::try_new(slice_subspace.map(|s| s.id()), slice_path, slice_range)
    else {
        return;
    };

    let max_ops = 4096;
    filter_ops(&mut ops, max_ops);

    let test_coordinate = (
        coordinate_subspace.id(),
        coordinate_path,
        coordinate_timestamp,
    );

    pollster::block_on(async {
        let mut store = MemoryStore::new();
        let mut splits = Vec::with_capacity(usize::from(target_split_count.get()));

        build_store(ops, &mut store).await;

        for namespace in [Family, Wiki, Project] {
            let Ok(acheived_splits) = store
                .split(
                    &namespace.id(),
                    &area_slice,
                    target_split_count,
                    slice_count,
                    slice_size,
                    &mut (&mut splits).into_consumer(),
                )
                .await;

            // Check A)
            assert_eq!(usize::from(acheived_splits.get()), splits.len());

            let (inclusions, sum_count, sum_size) = splits.iter().fold(
                (0u8, 0u64, 0u64),
                |(included, counted, sized), (subslice, summary)| {
                    let included = if subslice.includes(&test_coordinate) {
                        included.saturating_add(1)
                    } else {
                        included
                    };

                    let counted = counted.saturating_add(summary.count());
                    let sized = sized.saturating_add(summary.size());
                    (included, counted, sized)
                },
            );

            // Check B)
            assert!(sum_count <= slice_count);
            assert!(sum_size <= slice_size);

            // Check C)
            if area_slice.includes(&test_coordinate) {
                assert_eq!(inclusions, 1);
            } else {
                assert_eq!(inclusions, 0);
            }

            splits.clear();
        }
    })
});
