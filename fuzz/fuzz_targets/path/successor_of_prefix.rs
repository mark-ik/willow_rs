#![no_main]

use libfuzzer_sys::fuzz_target;
use willow_fuzz::path::*;

// MCL, MCC, MPL
fuzz_target!(|data: (PathRc, PathRc)| {
    let (baseline, candidate) = data;

    test_greater_but_not_prefixed(baseline, candidate);
});
