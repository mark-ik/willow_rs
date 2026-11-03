#![no_main]
use libfuzzer_sys::fuzz_target;

use order_theory::property_checks::*;
use order_theory::*;

use willow25::prelude::*;

fuzz_target!(|data: (
    AreaSlice,
    AreaSlice,
    AreaSlice,
    Entry,
    Entry,
    SubspaceId,
    Area
)| {
    let (t1, t2, t3, val1, val2, subspace_id, area) = data;

    assert_greatest_element(&t1, &t2, &t3);
    assert_hash(&t1, &t2, &t3);

    assert_eq!(t1.includes_grouping(&t2), t1 >= t2);

    assert_eq!(t1.strictly_includes_grouping(&t2), t1 > t2);

    assert_eq!(AreaSlice::full(), AreaSlice::greatest());
    assert!(AreaSlice::full().includes(&val1));

    assert_eq!(t1.is_full(), t1.is_greatest());

    match t1.intersection(&t2) {
        Ok(intersection) => {
            assert_eq!(
                t1.includes_in_intersection(&t2, &val1),
                intersection.includes(&val1)
            );
        }
        Err(_) => {
            assert!(!t1.includes_in_intersection(&t2, &val1));
        }
    }

    let subspace_area_slice: AreaSlice = AreaSlice::from_subspace(subspace_id.clone());

    assert_eq!(
        subspace_area_slice.includes(&val1),
        val1.subspace_id() == &subspace_id
    );

    // This might be a bit redundant? Not least because AreaSlices aren't pruned, Areas are.
    // It should still be true, though!
    if !t1.enclosing_area().admits_pruning_by(&val1) && t1.includes(&val2) {
        assert!(!val1.prunes(&val2));
    }

    // Check that if an area includes an area slice, then it also includes the `enclosing_area()`
    // of that slice (i.e. that the calculated enclosing area is the minimal area which includes
    // the slice)
    let area_as_area_slice = AreaSlice::from_area(&area);
    if area_as_area_slice >= t1 {
        assert!(area >= t1.enclosing_area())
    }
});
