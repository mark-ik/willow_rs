#![no_main]
use libfuzzer_sys::fuzz_target;

use order_theory::property_checks::*;
use order_theory::*;

use willow_data_model::prelude::*;

fuzz_target!(|data: (
    Area<3, 16, 16, [u8; 2]>,
    Area<3, 16, 16, [u8; 2]>,
    Area<3, 16, 16, [u8; 2]>,
    Entry<3, 16, 16, [u8; 2], [u8; 2], [u8; 2]>,
    Entry<3, 16, 16, [u8; 2], [u8; 2], [u8; 2]>,
    [u8; 2],
)| {
    let (t1, t2, t3, val1, val2, subspace_id) = data;

    assert_bounded_lattice(&t1, &t2, &t3);
    assert_hash(&t1, &t2, &t3);

    assert_eq!(t1.wdm_is_empty(), t1.is_least());
    if t1.wdm_is_empty() {
        assert!(!t1.wdm_includes(&val1));
    }

    assert_eq!(t1.wdm_includes_grouping(&t2), t1 >= t2);

    assert_eq!(t1.wdm_strictly_includes_grouping(&t2), t1 > t2);

    assert_eq!(t1.wdm_intersection(&t2), t1.greatest_lower_bound(&t2));

    assert_eq!(
        Area::<3, 16, 16, [u8; 2]>::full(),
        Area::<3, 16, 16, [u8; 2]>::greatest()
    );
    assert!(Area::<3, 16, 16, [u8; 2]>::full().wdm_includes(&val1));

    assert_eq!(t1.is_full(), t1.is_greatest());

    assert_eq!(
        t1.wdm_includes_in_intersection(&t2, &val1),
        t1.wdm_intersection(&t2).wdm_includes(&val1)
    );

    assert_eq!(
        Area::new_subspace(subspace_id).wdm_includes(&val1),
        val1.wdm_subspace_id() == &subspace_id
    );

    if !t1.admits_pruning_by(&val1) {
        if t1.wdm_includes(&val2) {
            assert!(!val1.wdm_prunes(&val2));
        }
    }
});
