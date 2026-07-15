#![no_main]

use libfuzzer_sys::fuzz_target;
use willow_fuzz::path::*;

fuzz_target!(|data: (PathRc, PathRc)| {
    let (baseline, candidate) = data;

    test_predecessor(baseline, candidate);
});
