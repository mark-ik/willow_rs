#![no_main]

use libfuzzer_sys::fuzz_target;
use ufotofu::pipe;
use willow25::reconciliation::{Fingerprint, LengthyAuthorisedEntry, Monoid};

// Generates a collection of LengthyAuthorisedEntries, plus three individual LengthyAuthorisedEntries.
// Checks:
//
//     A) That the fingerprint over the collection is the neutral fingerprint iff the collection is empty,
//     B) That combining the fingerprint over the collection with the neutral fingerprint results in the fingerprint over the collection,
//     C) That the ordering of the collection does not affect the value of the fingerprint (the commutative property), and
//     D) That the order of evaluation of the fingerprint over the three individual entries does not affect the value of the fingerprint (the associative property).

fuzz_target!(|data: (
    Vec<LengthyAuthorisedEntry>,
    LengthyAuthorisedEntry,
    LengthyAuthorisedEntry,
    LengthyAuthorisedEntry
)| {
    let (mut collection, a, b, c) = data;

    collection.truncate(4096);

    let mut fingerprint = Fingerprint::neutral();
    let mut ordered_fingerprint = Fingerprint::neutral();

    pollster::block_on(async {
        let Ok(()) = pipe(&collection, &mut fingerprint).await;

        // Check A)
        if collection.is_empty() {
            assert_eq!(fingerprint, Fingerprint::neutral())
        } else {
            assert_ne!(fingerprint, Fingerprint::neutral());
        }

        // Check B)
        assert_eq!(fingerprint, Fingerprint::neutral().combine(&fingerprint));

        // Check C)
        collection.sort_by(|a, b| a.entry().cmp(b.entry()));
        let Ok(()) = pipe(&collection, &mut ordered_fingerprint).await;
        assert_eq!(fingerprint, ordered_fingerprint);

        // Check D)
        let a = Fingerprint::new(&a).await;
        let b = Fingerprint::new(&b).await;
        let c = Fingerprint::new(&c).await;
        assert_eq!(a.combine(&b.combine(&c)), (a.combine(&b)).combine(&c));
    })
});
