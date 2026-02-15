#![no_main]

use codec_relative::proptest::assert_relative_codec;
use libfuzzer_sys::fuzz_target;
use ufotofu::codec_prelude::*;
use willow_data_model::groupings::private_interest::PrivateAreaContext;
use willow_data_model::prelude::*;

fuzz_target!(|data: (
    PrivateAreaContext<4, 4, 4, TestNamespace, TestSubspace>,
    Area<4, 4, 4, TestSubspace>,
    Area<4, 4, 4, TestSubspace>,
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
