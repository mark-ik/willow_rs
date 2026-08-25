#![no_main]
use libfuzzer_sys::fuzz_target;

use willow25::prelude::*;

fuzz_target!(|data: AuthorisedEntry| {
    // Simply generating an authorised entry checks that `AuthorisedEntry::arbitrary` doesn't crash.

    // Let's double-check that the generated entry is valid.
    assert!(data.authorisation_token().does_authorise(data.entry()));
});
