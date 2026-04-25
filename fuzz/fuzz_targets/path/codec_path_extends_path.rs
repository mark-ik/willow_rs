#![no_main]

use codec_relative::proptest::assert_relative_codec_canonic_and_known_len;
use libfuzzer_sys::fuzz_target;
use ufotofu::codec_prelude::*;
use willow_data_model::paths::path_extends_path::*;
use willow_data_model::prelude::*;

fuzz_target!(|data: (
    Path<4, 4, 4>,
    CodecPathExtendsPath<4, 4, 4>,
    CodecPathExtendsPath<4, 4, 4>,
    TestConsumer<u8, (), ()>,
    TestConsumer<u8, (), ()>,
    TestProducer<u8, (), ()>,
    TestProducer<u8, (), ()>,
)| {
    let (rel, t1, t2, c1, c2, p1, p2) = data;

    // The `pollster` crate lets you run async code in a sync closure.
    pollster::block_on(async {
        assert_relative_codec_canonic_and_known_len(&rel, &t1, &t2, c1, c2, p1, p2).await;
    });
});
