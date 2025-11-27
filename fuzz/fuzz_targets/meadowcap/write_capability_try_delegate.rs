#![no_main]

use libfuzzer_sys::fuzz_target;
use meadowcap::WriteCapability;
use signature::*;
use willow_data_model::prelude::*;

// Tell the fuzzer to generate the arguments we need
// for calling `assert_codec_canonic_and_known_len`.
fuzz_target!(|data: (
    WriteCapability<
        4,
        4,
        4,
        TestNamespace,
        TestNamespaceSignature,
        TestSubspace,
        TestSubspaceSignature,
    >,
    TestSubspaceSecret,
    Area<4, 4, 4, TestSubspace>,
    TestSubspace,
)| {
    let (mut cap, keypair, new_area, new_receiver) = data;

    let delegation_is_allowed = cap.granted_area().wdm_includes_grouping(&new_area)
        && cap.receiver() == &keypair.verifying_key();

    assert_eq!(
        cap.try_delegate(&keypair, new_area.clone(), new_receiver)
            .is_ok(),
        delegation_is_allowed,
        "try_delegate test: cap {:#?} new_area {:#?} new_receiver {:#?} keypair {:?}",
        cap,
        new_area,
        new_receiver,
        keypair,
    );
});
