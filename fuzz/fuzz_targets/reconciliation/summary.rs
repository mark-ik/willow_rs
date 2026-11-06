#![no_main]

use libfuzzer_sys::fuzz_target;
use willow25::{
    entry::Entrylike,
    reconciliation::{LengthyAuthorisedEntry, Monoid, Summary},
};

// Generates a collection of LengthyAuthorisedEntries, plus three individual Summaries.
// Checks:
//
//     A) That the summary over the collection is the neutral summary iff the collection is empty,
//     B) That the count component of the summary accurately reflects the number of entries in the collection,
//     C) That the size component of the summary accurately reflects the cumulative length of payloads of entries in the collection (saturating at u64::MAX),
//     D) That combining the summary over the collection with the neutral summary results in the summary over the collection,
//     E) That the order in which summaries are combined does not affect the value of the combined summary (the commutative property), and
//     F) That the order of evaluation of summary combinations does not affect the value of the combined summary (the associative property).

fuzz_target!(
    |data: (Vec<LengthyAuthorisedEntry>, Summary, Summary, Summary)| {
        let (mut collection, a, b, c) = data;

        collection.truncate(4096);

        pollster::block_on(async {
            let summary = Summary::from_entries(&collection);

            // Check A)
            if collection.is_empty() {
                assert_eq!(summary, Summary::neutral())
            } else {
                assert_ne!(summary, Summary::neutral());
            }

            // Check B)
            assert_eq!(collection.len() as u64, summary.count());

            // Check C)
            let total_size = collection.iter().fold(0u64, |total, entry| {
                total.saturating_add(entry.payload_length())
            });
            assert_eq!(total_size, summary.size());

            // Check D)
            assert_eq!(summary, Summary::neutral().combine(&summary));

            // Check E)
            assert_eq!(a.combine(&b), b.combine(&a));

            // Check F)
            assert_eq!(a.combine(&b.combine(&c)), (a.combine(&b)).combine(&c));
        })
    }
);
