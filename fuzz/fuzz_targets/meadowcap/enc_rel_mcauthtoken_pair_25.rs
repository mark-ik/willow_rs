#![no_main]

use codec_relative::proptest::assert_relative_codec;
use libfuzzer_sys::fuzz_target;
use ufotofu::codec_prelude::*;
use willow25::authorisation::AuthorisationToken;
use willow25::authorisation::PriorAuthedEntryEntryPair;

fuzz_target!(|data: (
    PriorAuthedEntryEntryPair,
    AuthorisationToken,
    AuthorisationToken,
    TestConsumer<u8, (), ()>,
    TestConsumer<u8, (), ()>,
    TestProducer<u8, (), ()>,
    TestProducer<u8, (), ()>,
)| {
    let (rel, t1, t2, c1, c2, p1, p2) = data;

    // The `pollster` crate lets you run async code in a sync closure.
    pollster::block_on(async {
        assert_relative_codec(&rel, &t1, &t2, c1, c2, p1, p2).await;
    });
});
