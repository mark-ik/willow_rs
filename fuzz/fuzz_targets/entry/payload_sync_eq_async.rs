#![no_main]
use libfuzzer_sys::fuzz_target;
use pollster::FutureExt;
use ufotofu::prelude::*;
use willow25::entry::Entry;
use willow25::prelude::*;

macro_rules! base_builder {
    ( ) => {
        Entry::builder()
            .now()
            .unwrap()
            .namespace_id([0; 32].into())
            .subspace_id([1; 32].into())
            .path(path!("/vacation/plan"))
    };
}

fuzz_target!(|data: TestProducer<u8, (), ()>| {
    let mut prod = data;

    if let Some(Err(_)) = prod.peek_last() {
        return;
    }

    let entry_sync = base_builder!().payload(prod.as_slice()).build().unwrap();

    let entry_async = base_builder!()
        .payload_async(&mut prod)
        .block_on()
        .unwrap()
        .build()
        .unwrap();

    assert_eq!(entry_sync.payload_length(), entry_async.payload_length());
    assert_eq!(entry_sync.payload_digest(), entry_async.payload_digest());
});
