#![no_main]

use libfuzzer_sys::fuzz_target;
use willow_fuzz::path::*;

fuzz_target!(|data: (PathRc<3, 3, 3>, PathRc<3, 3, 3>)| {
    let (baseline, candidate) = data;

    test_predecessor(baseline, candidate);
});
