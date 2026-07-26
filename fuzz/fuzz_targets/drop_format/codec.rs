#![no_main]
#![recursion_limit = "256"]

use std::fmt::Debug;

use codec::proptest::assert_codec;
use libfuzzer_sys::fuzz_target;
use ufotofu::codec_prelude::*;
use willow_fuzz::store::StoreOp;
use willow_fuzz::store::assert_store_equality;
use willow_fuzz::test_parameters::TestNamespace;
use willow25::drop_format::*;
use willow25::groupings::*;
use willow25::prelude::*;
use willow25::storage::*;

#[derive(Debug, Clone)]
struct DropFormatCodec(MemoryStore);

impl Encodable for DropFormatCodec {
    async fn encode<C>(&self, consumer: &mut C) -> Result<(), C::Error>
    where
        C: BulkConsumer<Item = u8> + ?Sized,
    {
        let namespaces = [
            TestNamespace::Family,
            TestNamespace::Project,
            TestNamespace::Wiki,
        ];

        // Sadly, we have to allocate and store all the entries here, as otherwise we deadlock on store access.
        let mut entries = vec![];

        let mut entry_consumer = (&mut entries).into_consumer();

        let mut store = self.0.clone();

        for namespace in namespaces.iter() {
            store
                .get_area(&namespace.id(), &Area::full(), &mut entry_consumer)
                .await
                .expect("memory store is infallible");
        }

        drop(entry_consumer);

        export_drop(
            &mut store,
            &mut entries.into_producer(),
            &mut DropEncoder::new(consumer),
        )
        .await
        .map_err(|err| match err {
            ExportDropError::ConsumerError(err) => match err {
                EncodeDropError::ConsumerError(err) => err,
                EncodeDropError::ConsumedBytesMismatch => panic!("byte count mismatch"),
                EncodeDropError::ArchitectureTooSmall => panic!("oversized payload"),
            },
            ExportDropError::EntryDeleted => {
                unreachable!("no entry should be deleted during encode")
            }
        })
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum DropFormatDecodeFailure {
    BadEntry,
    EntryDeleted,
    SliceError,
    ArchitectureTooSmall,
    OtherError(Blame),
}

impl Decodable for DropFormatCodec {
    type ErrorReason = DropFormatDecodeFailure;

    async fn decode<P>(
        producer: &mut P,
    ) -> Result<Self, DecodeError<P::Final, P::Error, Self::ErrorReason>>
    where
        P: BulkProducer<Item = u8> + ?Sized,
        Self: Sized,
    {
        let mut decoder = DropDecoder::from(producer.to_map_final(|_| ()));
        let mut store = MemoryStore::new();

        import_drop(&mut store, &mut decoder, true)
            .await
            .map_err(|err| match err {
                ImportDropError::ImportProducerError(err) => match err {
                    DecodeError::UnexpectedEndOfInput(()) => {
                        DecodeError::Other(DropFormatDecodeFailure::BadEntry)
                    }
                    DecodeError::ProducerError(err) => DecodeError::ProducerError(err),
                    DecodeError::Other(Blame::TheirFault) => {
                        DecodeError::Other(DropFormatDecodeFailure::BadEntry)
                    }
                    DecodeError::Other(Blame::OurFault) => {
                        DecodeError::Other(DropFormatDecodeFailure::OtherError(Blame::OurFault))
                    }
                },
                ImportDropError::SliceProducerError(_) => {
                    DecodeError::Other(DropFormatDecodeFailure::SliceError)
                }
                ImportDropError::StoreError(_err) => unreachable!("MemoryStore is infallible"),
                ImportDropError::SliceStreamBytesMismatch => {
                    DecodeError::Other(DropFormatDecodeFailure::BadEntry)
                }
                ImportDropError::EntryDeleted => {
                    DecodeError::Other(DropFormatDecodeFailure::EntryDeleted)
                }
                ImportDropError::VerificationError => {
                    DecodeError::Other(DropFormatDecodeFailure::BadEntry)
                }
                ImportDropError::ArchitectureTooSmall => {
                    DecodeError::Other(DropFormatDecodeFailure::ArchitectureTooSmall)
                }
                ImportDropError::PartialPayloadSliceEncountered => {
                    unreachable!("partial payload slices are not considered fatal errors")
                }
            })?;

        Ok(DropFormatCodec(store))
    }
}

impl PartialEq for DropFormatCodec {
    fn eq(&self, other: &Self) -> bool {
        let mut store_a = self.0.clone();

        let mut store_b = other.0.clone();

        let namespaces = [
            TestNamespace::Family,
            TestNamespace::Project,
            TestNamespace::Wiki,
        ];

        let mut equal = true;

        pollster::block_on(async {
            let mut entries = Vec::new();
            let mut entry_consumer = (&mut entries).into_consumer();
            for namespace in namespaces.iter() {
                store_a
                    .get_area(&namespace.id(), &Area::full(), &mut entry_consumer)
                    .await
                    .expect("memory store is infallible");
                store_b
                    .get_area(&namespace.id(), &Area::full(), &mut entry_consumer)
                    .await
                    .expect("memory store is infallible");
            }

            drop(entry_consumer);

            for entry in entries.iter() {
                let digest = Some(entry.payload_digest().clone());

                let entry_result_a = store_a
                    .get_entry(entry.namespace_id(), entry, digest.clone())
                    .await;

                let entry_result_b = store_b
                    .get_entry(entry.namespace_id(), entry, digest.clone())
                    .await;

                // To be stored at the same entry, prefix data must be verified at the entry payload.
                // The stored data are therefore equal if they are verified and have the same length.
                let prefix_result_a = store_a
                    .length_of_payload_prefix(entry.namespace_id(), entry, digest.clone())
                    .await;
                let prefix_result_b = store_b
                    .length_of_payload_prefix(entry.namespace_id(), entry, digest)
                    .await;

                equal &= (entry_result_a == entry_result_b) & (prefix_result_a == prefix_result_b);

                if !equal {
                    break;
                }
            }
        });
        equal
    }
}

impl Eq for DropFormatCodec {}

fuzz_target!(|data: (
    Box<[StoreOp]>,
    Box<[StoreOp]>,
    TestConsumer<u8, (), ()>,
    TestConsumer<u8, (), ()>,
    TestProducer<u8, (), ()>,
    TestProducer<u8, (), ()>,
)| {
    let (mut early_operations, mut late_operations, c1, c2, p1, p2) = data;

    for operations in [&mut early_operations, &mut late_operations].iter_mut() {
        for op in operations.iter_mut() {
            if let StoreOp::GetVerifiableStream { .. } = op {
                *op = StoreOp::Flush
            }
        }
    }

    let mut s1 = MemoryStore::new();
    let mut s2 = MemoryStore::new();

    // The `pollster` crate lets you run async code in a sync closure.
    pollster::block_on(async {
        assert_store_equality(&mut s1, &mut s2, &early_operations).await;

        let t1 = DropFormatCodec(s1);
        let t2 = DropFormatCodec(s2);
        assert_codec(&t1, &t2, c1, c2, p1, p2).await;

        let DropFormatCodec(mut s1) = t1;
        let DropFormatCodec(mut s2) = t2;

        assert_store_equality(&mut s1, &mut s2, &late_operations).await;
    });
    // println!("next!\n");
});
