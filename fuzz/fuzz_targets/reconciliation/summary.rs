#![no_main]

use libfuzzer_sys::fuzz_target;
use ufotofu::pipe;
use willow25::reconciliation::{LengthyAuthorisedEntry, Monoid, Summary};

// Generates a collection of LengthyAuthorisedEntries, plus three individual LengthyAuthorisedEntries.
// Checks:
//
//     A) That the summary over the collection is the neutral summary iff the collection is empty,
//     B) That the count component of the summary accurately reflects the number of entries in the collection,
//     C) That combining the summary over the collection with the neutral summary results in the summary over the collection,
//     D) That the ordering of the collection does not affect the value of the summary (the commutative property), and
//     E) That the order of evaluation of the summary over the three individual entries does not affect the value of the summary (the associative property).

fuzz_target!(|data: (
    Vec<LengthyAuthorisedEntry>,
    LengthyAuthorisedEntry,
    LengthyAuthorisedEntry,
    LengthyAuthorisedEntry
)| {
    let (mut collection, a, b, c) = data;

    collection.truncate(4096);

    let mut summary = Summary::default();
    let mut ordered_summary = Summary::default();

    pollster::block_on(async {
        let Ok(()) = pipe(&collection, &mut summary).await;

        // Check A)
        if collection.is_empty() {
            assert_eq!(summary, Summary::neutral())
        } else {
            assert_ne!(summary, Summary::neutral());
        }

        // Check B)
        assert_eq!(collection.len() as u64, summary.count());

        // Check C)
        assert_eq!(summary, Summary::neutral().combine(&summary));

        // Check D)
        collection.sort_by(|a, b| a.entry().cmp(b.entry()));
        let Ok(()) = pipe(&collection, &mut ordered_summary).await;
        assert_eq!(summary, ordered_summary);

        // Check E)
        let a = Summary::new(&a).await;
        let b = Summary::new(&b).await;
        let c = Summary::new(&c).await;
        assert_eq!(a.combine(&b.combine(&c)), (a.combine(&b)).combine(&c));
    })
});
