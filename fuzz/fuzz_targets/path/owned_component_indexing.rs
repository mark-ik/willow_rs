#![no_main]

use libfuzzer_sys::fuzz_target;
use willow_data_model::paths::OwnedComponent;
use willow25::MCL;

fuzz_target!(|data: (Vec<u8>, usize)| {
    let (buffer, index) = data;

    if buffer.len() > index {
        let owned_comp = OwnedComponent::<MCL>::new(&buffer);

        if let Ok(owned_comp) = owned_comp {
            assert_eq!(owned_comp[index], buffer[index]);
        }
    }
});
