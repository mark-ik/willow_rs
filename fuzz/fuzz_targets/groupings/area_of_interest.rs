#![no_main]
use libfuzzer_sys::fuzz_target;

use order_theory::property_checks::*;

use willow25::prelude::*;

fuzz_target!(|data: (AreaOfInterest, AreaOfInterest, AreaOfInterest,)| {
    let (t1, t2, t3) = data;

    assert_greatest_element(&t1, &t2, &t3);
    assert_hash(&t1, &t2, &t3);
});
