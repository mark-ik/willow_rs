#![no_main]
use libfuzzer_sys::fuzz_target;

use order_theory::property_checks::*;
use order_theory::*;

use willow25::prelude::*;

fuzz_target!(|data: (
    Range3d,
    Range3d,
    Range3d,
    (SubspaceId, Path, Timestamp),
    (SubspaceId, Path, Timestamp),
    Area,
)| {
    let (t1, t2, t3, val1, val2, area) = data;

    assert_greatest_element(&t1, &t2, &t3);
    assert_hash(&t1, &t2, &t3);

    assert_eq!(t1.includes_grouping(&t2), t1 >= t2);

    assert_eq!(t1.strictly_includes_grouping(&t2), t1 > t2);

    assert_eq!(Range3d::singleton(&val1).includes(&val2), val1 == val2);

    assert_eq!(Range3d::full(), Range3d::greatest());
    assert!(Range3d::full().includes(&val1));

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

    assert_eq!(area.includes(&val1), Range3d::from(area).includes(&val1));
});
