#![no_main]

use libfuzzer_sys::fuzz_target;
use willow25::prelude::*;

fuzz_target!(|data: (Vec<u8>, usize, u8)| {
    let (buffer, index, a_byte_to_swap) = data;

    let mut clone1 = buffer.clone();
    let mut clone2 = buffer.clone();

    let modified = clone2.as_mut_slice();

    if buffer.len() > index {
        let comp = Component::new_mut(clone1.as_mut_slice());

        if let Ok(comp) = comp {
            comp[index] = a_byte_to_swap;
            modified[index] = a_byte_to_swap;

            assert_eq!(comp.as_bytes(), modified);
        }
    }
});
