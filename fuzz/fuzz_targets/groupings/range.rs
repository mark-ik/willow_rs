#![no_main]
use libfuzzer_sys::fuzz_target;

use core::ops::RangeBounds;

use order_theory::property_checks::*;
use order_theory::*;

use willow_data_model::prelude::*;

fuzz_target!(
    |data: (TimeRange, TimeRange, TimeRange, Timestamp, Timestamp)| {
        let (t1, t2, t3, val1, val2) = data;

        assert_bounded_lattice(&t1, &t2, &t3);
        assert_hash(&t1, &t2, &t3);

        assert_eq!(t1.intersection(&t2), t1.greatest_lower_bound(&t2));

        assert_eq!(t1.is_empty(), t1.is_least());
        if t1.is_empty() {
            assert!(!t1.contains(&val1));
        }

        assert_eq!(TimeRange::singleton(val1).contains(&val2), val1 == val2);

        assert_eq!(TimeRange::full(), TimeRange::greatest());
        assert!(TimeRange::full().contains(&val1));

        assert_eq!(t1.is_full(), t1.is_greatest());

        assert_eq!(t1.includes_range(&t2), t1 >= t2);

        assert_eq!(t1.strictly_includes_range(&t2), t1 > t2);

        assert_eq!(
            t1.does_intersection_include_value(&t2, &val1),
            t1.intersection(&t2).contains(&val1)
        );
    }
);
