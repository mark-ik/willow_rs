#![no_main]

use std::convert::Infallible;
use std::fs::{exists, remove_dir_all};
use std::num::NonZeroU8;

use libfuzzer_sys::fuzz_target;

use ufotofu::IntoConsumer;
use ufotofu::codec_prelude::Either::{self, Left};
use ufotofu::consumer::compat::fn_mut::ClosureConsumer;
use willow_fuzz::store::*;
use willow_fuzz::test_parameters::TestNamespace::{Family, Project, Wiki};
use willow_fuzz::test_parameters::TestSubspace;
use willow25::prelude::*;
use willow25::storage::{PersistentStore, SplittableStore};

// Build a store from a random sequence of insert/forget operations. Additionally construct both a
// plausible coordinate (SubspaceId, Path, Timestamp) and a plausible AreaSlice.
// Then (for each namespace), check:
//  A   That SplittableStore::split correctly returns the number of subslices created,
//  B)  That SplittableStore::split returns subslices which exactly cover the inclusions of the
//      AreaSlice that was split (that is, if the parent AreaSlice includes an Entry, then
//      exactly one subslice from the split also contains it, else no subslice does), and
//  C)  That the fingerprint returned alongside each subslice agrees with the fingerprint
//      calculated manually over the entries retrieved when querying the store for that subslice.

fuzz_target!(|data: (
    // Operations to build the store
    Vec<StoreOp>,
    // AreaSlice to be split
    Option<TestSubspace>,
    Path,
    ReconciliationRange,
    // Number of subslices to split into
    NonZeroU8,
    // Test coordinate to check inclusion properties
    TestSubspace,
    Path,
    Timestamp,
)| {
    if exists("./fuzz_store/").unwrap() {
        remove_dir_all("./fuzz_store/").unwrap();
    }

    let (
        mut ops,
        slice_subspace,
        slice_path,
        slice_range,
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
        let mut store = PersistentStore::new("./fuzz_store/").await.unwrap();
        let mut splits = Vec::with_capacity(usize::from(target_split_count.get()));

        build_store(ops, &mut store).await;

        for namespace in [Family, Wiki, Project] {
            let acheived_splits = store
                .split(
                    &namespace.id(),
                    &area_slice,
                    target_split_count,
                    &mut (&mut splits).into_consumer(),
                )
                .await
                .unwrap();

            // Check A)
            assert_eq!(usize::from(acheived_splits.get()), splits.len());

            let inclusions = splits.iter().fold(0u8, |included, (subslice, _)| {
                if subslice.includes(&test_coordinate) {
                    included.saturating_add(1)
                } else {
                    included
                }
            });

            // Check B)
            if area_slice.includes(&test_coordinate) {
                assert_eq!(inclusions, 1);
            } else {
                assert_eq!(inclusions, 0);
            }

            // Check C)

            for (subslice, fingerprint) in &splits {
                let mut reference_fingerprint = Fingerprint::neutral();

                let mut fingerprinter = ClosureConsumer::new(
                    async |value: Either<LengthyAuthorisedEntry, Infallible>| {
                        let Left(entry) = value;

                        reference_fingerprint.combine_in_place(&Fingerprint::new(&entry));

                        Ok::<(), Infallible>(())
                    },
                );

                store
                    .get_region(&namespace.id(), &subslice, &mut fingerprinter)
                    .await
                    .unwrap();

                assert_eq!(fingerprint, &reference_fingerprint);
            }

            splits.clear();
        }
    })
});
