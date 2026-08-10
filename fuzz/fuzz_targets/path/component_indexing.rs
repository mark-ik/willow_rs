#![no_main]

use libfuzzer_sys::fuzz_target;
use willow25::prelude::*;

fuzz_target!(|data: (Vec<u8>, usize)| {
    let (buffer, index) = data;

    if buffer.len() > index {
        let comp = Component::new(&buffer);

        if let Ok(comp) = comp {
            assert_eq!(comp[index], buffer[index]);
        }
    }
});
