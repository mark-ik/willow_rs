#![no_main]
use libfuzzer_sys::fuzz_target;

use order_theory::property_checks::*;

use willow_data_model::prelude::*;

fuzz_target!(|data: (
    AreaOfInterest<3, 16, 16, [u8; 2]>,
    AreaOfInterest<3, 16, 16, [u8; 2]>,
    AreaOfInterest<3, 16, 16, [u8; 2]>,
)| {
    let (t1, t2, t3) = data;

    assert_greatest_element(&t1, &t2, &t3);
    assert_hash(&t1, &t2, &t3);
});
