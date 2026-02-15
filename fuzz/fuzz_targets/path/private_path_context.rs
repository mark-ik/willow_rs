#![no_main]

use codec_relative::proptest::assert_relative_codec;
use ufotofu::codec_prelude::*;
use willow_data_model::paths::private::PrivatePathContext;
use willow_data_model::paths::Path;

use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: (
    Path<4, 4, 4>,
    Path<4, 4, 4>,
    PrivatePathContext<4, 4, 4>,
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
