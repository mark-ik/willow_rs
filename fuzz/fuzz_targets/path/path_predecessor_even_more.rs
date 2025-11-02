#![no_main]

use libfuzzer_sys::fuzz_target;
use willow_fuzz::path::*;

fuzz_target!(|data: (PathRc<4, 4, 16>, PathRc<4, 4, 16>)| {
    let (baseline, candidate) = data;

    test_predecessor(baseline, candidate);
});
