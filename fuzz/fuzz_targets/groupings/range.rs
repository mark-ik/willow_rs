#![no_main]
use libfuzzer_sys::fuzz_target;

use core::ops::RangeBounds;

use order_theory::property_checks::*;
use order_theory::*;

use willow_data_model::prelude::*;

fuzz_target!(
    |data: (TimeRange, TimeRange, TimeRange, Timestamp, Timestamp)| {
        let (t1, t2, t3, val1, val2) = data;

        assert_greatest_element(&t1, &t2, &t3);
        assert_hash(&t1, &t2, &t3);

        assert_eq!(TimeRange::singleton(val1).contains(&val2), val1 == val2);

        assert_eq!(TimeRange::full(), TimeRange::greatest());
        assert!(TimeRange::full().contains(&val1));

        assert_eq!(t1.is_full(), t1.is_greatest());

        assert_eq!(
            t1.includes_willow_range(&t2),
            t1 >= t2,
            "t1 {:?} t2 {:?}, t1.partial_cmp(t2) {:?}",
            t1,
            t2,
            t1.partial_cmp(&t2)
        );

        assert_eq!(t1.strictly_includes_willow_range(&t2), t1 > t2);

        match t1.intersection_willow_range(&t2) {
            Ok(intersection) => {
                assert_eq!(
                    t1.includes_value_in_intersection(&t2, &val1),
                    intersection.contains(&val1)
                );
            }
            Err(_) => {
                assert!(!t1.includes_value_in_intersection(&t2, &val1));
            }
        }
    }
);
