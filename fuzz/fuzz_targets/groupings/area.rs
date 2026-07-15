#![no_main]
use libfuzzer_sys::fuzz_target;

use order_theory::property_checks::*;
use order_theory::*;

use willow25::prelude::*;

fuzz_target!(|data: (Area, Area, Area, Entry, Entry, SubspaceId,)| {
    let (t1, t2, t3, val1, val2, subspace_id) = data;

    assert_greatest_element(&t1, &t2, &t3);
    assert_hash(&t1, &t2, &t3);

    assert_eq!(t1.includes_grouping(&t2), t1 >= t2);

    assert_eq!(t1.strictly_includes_grouping(&t2), t1 > t2);

    assert_eq!(Area::full(), Area::greatest());
    assert!(Area::full().includes(&val1));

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

    assert_eq!(
        Area::new_subspace_area(subspace_id.clone()).includes(&val1),
        val1.subspace_id() == &subspace_id
    );

    if !t1.admits_pruning_by(&val1) && t1.includes(&val2) {
        assert!(!val1.prunes(&val2));
    }
});
