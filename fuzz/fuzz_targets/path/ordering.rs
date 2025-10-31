#![no_main]
use libfuzzer_sys::fuzz_target;

use order_theory::property_checks::*;

use willow25::prelude::*;

fuzz_target!(|data: (Path, Path, Path)| {
    let (t1, t2, t3) = data;

    assert_bounded_lattice(&t1, &t2, &t3);
    assert_predecessor_except_for_least(&t1, &t2, &t3);
    assert_successor_except_for_greatest(&t1, &t2, &t3);
});
