#![no_main]

use libfuzzer_sys::fuzz_target;
use willow_data_model::paths::Component;
use willow25::MCL;

fuzz_target!(|data: (Vec<u8>, usize)| {
    let (buffer, index) = data;

    if buffer.len() > index {
        let comp = Component::<MCL>::new(&buffer);

        if let Ok(comp) = comp {
            assert_eq!(comp[index], buffer[index]);
        }
    }
});
