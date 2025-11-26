#![no_main]
use libfuzzer_sys::fuzz_target;

use order_theory::property_checks::*;
use order_theory::*;

use willow_data_model::prelude::*;

fuzz_target!(|data: (
    Range3d<4, 4, 4, TestSubspace>,
    Range3d<4, 4, 4, TestSubspace>,
    Range3d<4, 4, 4, TestSubspace>,
    (TestSubspace, Path<4, 4, 4>, Timestamp),
    (TestSubspace, Path<4, 4, 4>, Timestamp),
    Area<4, 4, 4, TestSubspace>,
)| {
    let (t1, t2, t3, val1, val2, area) = data;

    assert_greatest_element(&t1, &t2, &t3);
    assert_hash(&t1, &t2, &t3);

    assert_eq!(t1.wdm_includes_grouping(&t2), t1 >= t2);

    assert_eq!(t1.wdm_strictly_includes_grouping(&t2), t1 > t2);

    assert_eq!(
        Range3d::<4, 4, 4, TestSubspace>::singleton(&val1).wdm_includes(&val2),
        val1 == val2
    );

    assert_eq!(
        Range3d::<4, 4, 4, TestSubspace>::full(),
        Range3d::<4, 4, 4, TestSubspace>::greatest()
    );
    assert!(Range3d::<4, 4, 4, TestSubspace>::full().wdm_includes(&val1));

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
        area.wdm_includes(&val1),
        Range3d::from(area).wdm_includes(&val1)
    );
});
