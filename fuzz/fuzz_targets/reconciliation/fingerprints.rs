#![no_main]

use libfuzzer_sys::fuzz_target;
use willow25::reconciliation::{Fingerprint, LengthyAuthorisedEntry, Monoid};

// Generates a collection of LengthyAuthorisedEntries, plus three Fingerprints.
// Checks:
//
//     A) That the fingerprint over the collection is the neutral fingerprint iff the collection is empty,
//     B) That combining the fingerprint over the collection with the neutral fingerprint results in the fingerprint over the collection,
//     C) That the order in which fingerprints are combined does not affect the value of the combined fingerprint (the commutative property), and
//     D) That the order of evaluation of fingerprint combinations does not affect the value of the combined fingerprint (the associative property).

fuzz_target!(|data: (
    Vec<LengthyAuthorisedEntry>,
    Fingerprint,
    Fingerprint,
    Fingerprint
)| {
    let (mut collection, a, b, c) = data;

    collection.truncate(4096);

    pollster::block_on(async {
        let fingerprint = Fingerprint::from_entries(collection.iter());

        // Check A)
        if collection.is_empty() {
            assert_eq!(fingerprint, Fingerprint::neutral())
        } else {
            assert_ne!(fingerprint, Fingerprint::neutral());
        }

        // Check B)
        assert_eq!(fingerprint, Fingerprint::neutral().combine(&fingerprint));

        // Check C)
        assert_eq!(a.combine(&b), b.combine(&a));

        // Check D)
        assert_eq!(a.combine(&b.combine(&c)), (a.combine(&b)).combine(&c));
    })
});
