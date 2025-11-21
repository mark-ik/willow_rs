#![no_main]

use codec::proptest::assert_codec_canonic_and_known_len;
use libfuzzer_sys::fuzz_target;
use meadowcap::raw::PossiblyValidWriteCapability;
use ufotofu::codec_prelude::*;
use willow_data_model::test_parameters::*;

// Tell the fuzzer to generate the arguments we need
// for calling `assert_codec_canonic_and_known_len`.
fuzz_target!(|data: (
    PossiblyValidWriteCapability<
        4,
        4,
        4,
        TestNamespace,
        TestNamespaceSignature,
        TestSubspace,
        TestSubspaceSignature,
    >,
    PossiblyValidWriteCapability<
        4,
        4,
        4,
        TestNamespace,
        TestNamespaceSignature,
        TestSubspace,
        TestSubspaceSignature,
    >,
    TestConsumer<u8, (), ()>,
    TestConsumer<u8, (), ()>,
    TestProducer<u8, (), ()>,
    TestProducer<u8, (), ()>,
)| {
    let (t1, t2, c1, c2, p1, p2) = data;

    // The `pollster` crate lets you run async code in a sync closure.
    pollster::block_on(async {
        assert_codec_canonic_and_known_len(&t1, &t2, c1, c2, p1, p2).await;
    });
});
