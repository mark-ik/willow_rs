#![no_main]

use libfuzzer_sys::fuzz_target;
use willow_data_model::paths::OwnedComponent;
use willow_fuzz::all_the_ranges::Ranges;
use willow25::MCL;

fuzz_target!(|data: (Vec<u8>, Ranges)| {
    let (buffer, range) = data;

    let owned_comp = OwnedComponent::<MCL>::new(&buffer);

    if let Ok(owned_comp) = owned_comp {
        match range {
            Ranges::Range(r) => {
                if r.end > buffer.len() {
                    return;
                }
                assert_eq!(owned_comp[r.clone()].as_bytes(), &buffer[r]);
            }
            Ranges::RangeFrom(r) => {
                if r.start > buffer.len() {
                    return;
                }
                assert_eq!(owned_comp[r.clone()].as_bytes(), &buffer[r]);
            }
            Ranges::RangeFull => {
                assert_eq!(owned_comp[..].as_bytes(), &buffer[..]);
            }
            Ranges::RangeTo(r) => {
                if r.end > buffer.len() {
                    return;
                }
                assert_eq!(owned_comp[r.clone()].as_bytes(), &buffer[r]);
            }
            Ranges::RangeInclusive(r) => {
                if r.end() >= &buffer.len() {
                    return;
                }
                assert_eq!(owned_comp[r.clone()].as_bytes(), &buffer[r]);
            }
            Ranges::RangeToInclusive(r) => {
                if r.end >= buffer.len() {
                    return;
                }
                assert_eq!(owned_comp[r.clone()].as_bytes(), &buffer[r]);
            }
        }
    }
});
