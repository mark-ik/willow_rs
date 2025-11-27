#![no_main]
use libfuzzer_sys::fuzz_target;

use order_theory::property_checks::*;
use order_theory::*;

use willow_data_model::prelude::*;

fuzz_target!(|data: (
    Area<4, 4, 4, TestSubspace>,
    Area<4, 4, 4, TestSubspace>,
    Area<4, 4, 4, TestSubspace>,
    Entry<4, 4, 4, TestSubspace, TestSubspace, TestSubspace>,
    Entry<4, 4, 4, TestSubspace, TestSubspace, TestSubspace>,
    TestSubspace,
)| {
    let (t1, t2, t3, val1, val2, subspace_id) = data;

    assert_greatest_element(&t1, &t2, &t3);
    assert_hash(&t1, &t2, &t3);

    assert_eq!(t1.wdm_includes_grouping(&t2), t1 >= t2);

    assert_eq!(t1.wdm_strictly_includes_grouping(&t2), t1 > t2);

    assert_eq!(
        Area::<4, 4, 4, TestSubspace>::full(),
        Area::<4, 4, 4, TestSubspace>::greatest()
    );
    assert!(Area::<4, 4, 4, TestSubspace>::full().wdm_includes(&val1));

    assert_eq!(t1.is_full(), t1.is_greatest());

    match t1.wdm_intersection(&t2) {
        Ok(intersection) => {
            assert_eq!(
                t1.wdm_includes_in_intersection(&t2, &val1),
                intersection.wdm_includes(&val1)
            );
        }
        Err(_) => {
            assert!(!t1.wdm_includes_in_intersection(&t2, &val1));
        }
    }

    assert_eq!(
        Area::new_subspace_area(subspace_id).wdm_includes(&val1),
        val1.wdm_subspace_id() == &subspace_id
    );

    if !t1.admits_pruning_by(&val1) {
        if t1.wdm_includes(&val2) {
            assert!(!val1.wdm_prunes(&val2));
        }
    }
});
