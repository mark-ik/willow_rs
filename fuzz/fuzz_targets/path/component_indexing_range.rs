#![no_main]

use libfuzzer_sys::fuzz_target;
use willow25::MCL;
use willow_data_model::paths::Component;

use willow_fuzz::all_the_ranges::Ranges;

fuzz_target!(|data: (Vec<u8>, Ranges)| {
    let (buffer, range) = data;

    let comp = Component::<MCL>::new(&buffer);

    if let Ok(comp) = comp {
        match range {
            Ranges::Range(r) => {
                if r.end > buffer.len() {
                    return;
                }
                assert_eq!(comp[r.clone()].as_bytes(), &buffer[r]);
            }
            Ranges::RangeFrom(r) => {
                if r.start > buffer.len() {
                    return;
                }
                assert_eq!(comp[r.clone()].as_bytes(), &buffer[r]);
            }
            Ranges::RangeFull => {
                assert_eq!(comp[..].as_bytes(), &buffer[..]);
            }
            Ranges::RangeTo(r) => {
                if r.end > buffer.len() {
                    return;
                }
                assert_eq!(comp[r.clone()].as_bytes(), &buffer[r]);
            }
            Ranges::RangeInclusive(r) => {
                if r.end() >= &buffer.len() {
                    return;
                }
                assert_eq!(comp[r.clone()].as_bytes(), &buffer[r]);
            }
            Ranges::RangeToInclusive(r) => {
                if r.end >= buffer.len() {
                    return;
                }
                assert_eq!(comp[r.clone()].as_bytes(), &buffer[r]);
            }
        }
    }
});
