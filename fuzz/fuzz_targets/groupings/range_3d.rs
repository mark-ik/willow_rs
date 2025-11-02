#![no_main]
use libfuzzer_sys::fuzz_target;

use order_theory::property_checks::*;
use order_theory::*;

use willow_data_model::prelude::*;

fuzz_target!(|data: (
    Range3d<3, 16, 16, [u8; 2]>,
    Range3d<3, 16, 16, [u8; 2]>,
    Range3d<3, 16, 16, [u8; 2]>,
    ([u8; 2], Path<3, 16, 16>, Timestamp),
    ([u8; 2], Path<3, 16, 16>, Timestamp),
    Area<3, 16, 16, [u8; 2]>,
)| {
    let (t1, t2, t3, val1, val2, area) = data;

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
        Range3d::<3, 16, 16, [u8; 2]>::singleton(&val1).wdm_includes(&val2),
        val1 == val2
    );

    assert_eq!(
        Range3d::<3, 16, 16, [u8; 2]>::full(),
        Range3d::<3, 16, 16, [u8; 2]>::greatest()
    );
    assert!(Range3d::<3, 16, 16, [u8; 2]>::full().wdm_includes(&val1));

    assert_eq!(t1.is_full(), t1.is_greatest());

    assert_eq!(
        t1.wdm_includes_in_intersection(&t2, &val1),
        t1.wdm_intersection(&t2).wdm_includes(&val1)
    );

    assert_eq!(
        area.wdm_includes(&val1),
        Range3d::from(area).wdm_includes(&val1)
    );
});
