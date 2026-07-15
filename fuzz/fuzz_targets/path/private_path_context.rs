#![no_main]

use codec_relative::proptest::assert_relative_codec;
use ufotofu::codec_prelude::*;

use libfuzzer_sys::fuzz_target;
use willow25::paths::{Path, private_context::PrivatePathContext};

fuzz_target!(|data: (
    Path,
    Path,
    PrivatePathContext,
    TestConsumer<u8, (), ()>,
    TestConsumer<u8, (), ()>,
    TestProducer<u8, (), ()>,
    TestProducer<u8, (), ()>
)| {
    let (t1, t2, rel, c1, c2, p1, p2) = data;

    pollster::block_on(async {
        assert_relative_codec(&rel, &t1, &t2, c1, c2, p1, p2).await;
    });
});
