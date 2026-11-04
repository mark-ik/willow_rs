#![no_main]
use libfuzzer_sys::fuzz_target;

use willow25::prelude::*;

// Construct a random AreaSlice and check that:
//  A) The limits of the AreaSlice's inner ReconciliationRange are normalised to the subspace of the AreaSlice, and
//  B) The limits of the AreaSlice's inner ReconciliationRange are normalised to the path prefix of the AreaSlice.

fuzz_target!(|area_slice: AreaSlice| {
    // Check A)
    if let Some(subspace_id) = area_slice.subspace() {
        assert_eq!(
            area_slice.reconciliation_range().start().subspace_id(),
            subspace_id
        );
        if let Some(end) = area_slice.reconciliation_range().end() {
            assert_eq!(end.subspace_id(), subspace_id);
        }
    }

    // Check B)
    assert!(
        area_slice
            .reconciliation_range()
            .start()
            .path()
            .is_prefixed_by(area_slice.path())
    );

    if let Some(end) = area_slice.reconciliation_range().end() {
        assert!(end.path().is_prefixed_by(area_slice.path()));
    }
});
