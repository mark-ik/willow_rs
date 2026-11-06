#![no_main]
use libfuzzer_sys::fuzz_target;

use willow25::prelude::*;

// Construct a random Area, and a random ReconciliationRange. Construct the AreaSlice which is the intersection of these.
// If construction of the AreaSlice succeeds, check that:
//  A) An entry is included in the AreaSlice iff it is included in both the Area and the ReconciliationRange,
//  B) The limits of the AreaSlice's inner ReconciliationRange are normalised to the subspace of the Area, and
//  C) The limits of the AreaSlice's inner ReconciliationRange are normalised to the path prefix of the Area.
//
// If constructing the AreaSlice results in an error, check that:
//  D) The intersection is empty, such that an entry cannot belong to both the Area and the ReconciliationRange.

fuzz_target!(
    |data: (Option<SubspaceId>, Path, ReconciliationRange, Entry,)| {
        let (subspace, path, reconciliation_range, entry) = data;

        let area = Area::new(subspace.clone(), path.clone(), TimeRange::full());

        if let Ok(area_slice) =
            AreaSlice::try_new(subspace.clone(), path.clone(), reconciliation_range.clone())
        {
            // Check A)
            assert_eq!(
                area_slice.includes(&entry),
                area.includes(&entry) && reconciliation_range.includes(&entry)
            );

            // Check B)
            if let Some(subspace_id) = &subspace {
                assert_eq!(
                    area_slice.reconciliation_range().start().subspace_id(),
                    subspace_id
                );
                if let Some(end) = area_slice.reconciliation_range().end() {
                    assert_eq!(end.subspace_id(), subspace_id);
                }
            }

            // Check C)
            assert!(
                area_slice
                    .reconciliation_range()
                    .start()
                    .path()
                    .is_prefixed_by(&path)
            );

            if let Some(end) = area_slice.reconciliation_range().end() {
                assert!(end.path().is_prefixed_by(&path));
            }
        } else {
            // Constructing the area slice should only result in an error when there is an empty overlap between the
            // area and the reconciliation range. Therefore it should be impossible for an entry to be included by
            // both in this case.

            // Check D)
            assert!(!(area.includes(&entry) && reconciliation_range.includes(&entry)))
        }
    }
);
