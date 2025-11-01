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

    assert_eq!(t1.is_empty(), t1.is_least());
    if t1.is_empty() {
        assert!(!t1.includes(&val1));
    }

    assert_eq!(t1.includes_range_3d(&t2), t1 >= t2);

    assert_eq!(t1.strictly_includes_range_3d(&t2), t1 > t2);

    assert_eq!(t1.intersection(&t2), t1.greatest_lower_bound(&t2));

    assert_eq!(
        Range3d::<3, 16, 16, [u8; 2]>::singleton(&val1).includes(&val2),
        val1 == val2
    );

    assert_eq!(
        Range3d::<3, 16, 16, [u8; 2]>::full(),
        Range3d::<3, 16, 16, [u8; 2]>::greatest()
    );
    assert!(Range3d::<3, 16, 16, [u8; 2]>::full().includes(&val1));

    assert_eq!(t1.is_full(), t1.is_greatest());

    assert_eq!(
        t1.does_intersection_include_value(&t2, &val1),
        t1.intersection(&t2).includes(&val1)
    );

    assert_eq!(area.includes(&val1), Range3d::from(area).includes(&val1));
});
