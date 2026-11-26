#![no_main]
#![recursion_limit = "256"]

use std::fmt::Debug;

use arbitrary::Arbitrary;
use willow_fuzz::store::{build_store, filter_ops};

use libfuzzer_sys::fuzz_target;
use ufotofu::codec_prelude::*;
use willow_fuzz::store::StoreOp;
use willow_fuzz::test_parameters::TestNamespace;
use willow_fuzz::test_parameters::TestSubspace;
use willow25::drop_format::*;
use willow25::groupings::*;
use willow25::prelude::*;
use willow25::storage::*;

#[derive(Debug, Arbitrary)]
enum TestKind {
    ArbitraryBytes(Vec<u8>),
    CorruptedEncoding(Vec<StoreOp>, Vec<(usize, u8)>),
}

fuzz_target!(|data: (TestKind, bool)| {
    let (kind, skip_incompatible_slices) = data;
    pollster::block_on(async {
        let mut store = MemoryStore::new();
        match kind {
            TestKind::ArbitraryBytes(bytes) => {
                let mut drop_decoder = DropDecoder::new(bytes.into_producer());
                let _result =
                    import_drop(&mut store, &mut drop_decoder, skip_incompatible_slices).await;
            }
            TestKind::CorruptedEncoding(mut store_ops, corruptions) => {
                let keep_at_most = 4096;
                filter_ops(&mut store_ops, keep_at_most);

                let mut to_encode = MemoryStore::new();
                build_store(store_ops, &mut to_encode).await;

                let mut encoding = Vec::new();

                let mut byte_consumer = (&mut encoding).into_consumer();

                let mut encoder = DropEncoder::new(&mut byte_consumer);

                let mut entries = Vec::new();
                let mut entry_consumer = (&mut entries).into_consumer();
                for namespace in [
                    TestNamespace::Family,
                    TestNamespace::Project,
                    TestNamespace::Wiki,
                ]
                .map(|n| n.id())
                {
                    for subspace_area in [
                        TestSubspace::Alfie,
                        TestSubspace::Betty,
                        TestSubspace::Dalton,
                        TestSubspace::Gemma,
                    ]
                    .map(|s| Area::new_subspace_area(s.id()))
                    {
                        let Ok(()) = store
                            .get_area(&namespace, &subspace_area, &mut entry_consumer)
                            .await;
                    }
                }
                drop(entry_consumer);

                let _export_result =
                    export_drop(&mut to_encode, &mut entries.into_producer(), &mut encoder).await;

                drop(encoder);
                drop(byte_consumer);

                let length_of_encoding = encoding.len();

                for (location, error) in corruptions {
                    encoding[location % length_of_encoding] ^= error;
                }

                let _import_result = import_drop(
                    &mut store,
                    &mut DropDecoder::new(encoding.into_producer()),
                    skip_incompatible_slices,
                )
                .await;
            }
        }
    });
});
