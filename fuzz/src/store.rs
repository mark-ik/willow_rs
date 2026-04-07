use arbitrary::Arbitrary;
use bab_rs::generic::storage::verifiable_streaming::SliceStreamingOptions;
use ufotofu::prelude::*;
use ufotofu::producer::clone_from_owned_slice;
use willow25::{
    prelude::*,
    storage::{
        CreateEntryError, GetPayloadSliceError, GetVerifiableStreamError,
        InsertEntryWithPayloadError, StoreOrConsumerError,
    },
};

use crate::test_parameters::{TestNamespace, TestPayload, TestSubspace, write_cap};

// There is no store op corresponding to the `PayloadPrefixStore::append_to_payload_prefix` method, because creating a valid stream will be impossible for the fuzzer.
#[derive(Arbitrary, Debug)]
pub enum StoreOp {
    ///////////
    // Store //
    ///////////
    CreateEntry {
        namespace: TestNamespace,
        subspace: TestSubspace,
        path: Path,
        timestamp: Timestamp,
        payload: TestPayload,
        use_correct_length: bool,
        nondestructive: bool,
    },
    InsertEntry {
        namespace: TestNamespace,
        subspace: TestSubspace,
        path: Path,
        timestamp: Timestamp,
        payload: TestPayload,
        insert_with_payload: bool,
        use_correct_length: bool,
        use_correct_digest: bool,
    },
    ForgetEntry {
        namespace: TestNamespace,
        subspace: TestSubspace,
        path: Path,
        payload: Option<TestPayload>,
    },
    ForgetArea {
        namespace: TestNamespace,
        area: Area,
    },
    ForgetNamespace {
        namespace: TestNamespace,
    },
    GetEntry {
        namespace: TestNamespace,
        subspace: TestSubspace,
        path: Path,
        payload: Option<TestPayload>,
    },
    GetEntryAndPayloadSlice {
        namespace: TestNamespace,
        subspace: TestSubspace,
        path: Path,
        payload: Option<TestPayload>,
        start: u64,
        length: u64,
    },
    GetPayloadSlice {
        namespace: TestNamespace,
        subspace: TestSubspace,
        path: Path,
        payload: Option<TestPayload>,
        start: u64,
        length: u64,
    },
    GetArea {
        namespace: TestNamespace,
        area: Area,
    },
    Flush,
    ////////////////////////
    // PayloadPrefixStore //
    ////////////////////////
    // There is no store op corresponding to the `PayloadPrefixStore::append_to_payload_prefix` method, because creating a valid stream will be impossible for the fuzzer.
    LengthOfPayloadPrefix {
        namespace: TestNamespace,
        subspace: TestSubspace,
        path: Path,
        payload: Option<TestPayload>,
    },
    GetPrefixStreamResumptionInfo {
        namespace: TestNamespace,
        subspace: TestSubspace,
        path: Path,
        payload: Option<TestPayload>,
    },
    GetVerifiableStream {
        namespace: TestNamespace,
        subspace: TestSubspace,
        path: Path,
        payload: Option<TestPayload>,
        start: u64,
        length: u64,
        stream_options: SliceStreamingOptions,
        c: TestConsumer<u8, (), u16>,
    },
}

/// Panics if and only if the two stores do not exhibit equivalent behaviour upon executing the given `ops`.
pub async fn assert_store_equality<Store1, Store2>(
    store1: &mut Store1,
    store2: &mut Store2,
    ops: &[StoreOp],
) where
    Store1: Store + PayloadPrefixStore,
    Store2: Store + PayloadPrefixStore,
    Store1::InternalError: std::fmt::Debug,
    Store2::InternalError: std::fmt::Debug,
{
    for op in ops.iter() {
        match op {
            StoreOp::CreateEntry {
                namespace,
                subspace,
                path,
                timestamp,
                payload,
                use_correct_length,
                nondestructive,
            } => {
                let namespace_id = namespace.id();

                let subspace_id = subspace.id();
                let subspace_secret = subspace.secret();

                let write_capability = write_cap(namespace, &subspace_id);

                let payload_data = payload.clone().data();

                let mut payload_producer1 = clone_from_owned_slice(payload_data.clone());
                let mut payload_producer2 = clone_from_owned_slice(payload_data);
                let payload_length = if *use_correct_length {
                    payload.len() as u64
                } else {
                    17
                };

                if *nondestructive {
                    match (
                        store1
                            .create_entry_nondestructive(
                                &namespace_id,
                                &subspace_id,
                                path,
                                *timestamp,
                                &mut payload_producer1,
                                payload_length,
                                &write_capability,
                                &subspace_secret,
                            )
                            .await,
                        store2
                            .create_entry_nondestructive(
                                &namespace_id,
                                &subspace_id,
                                path,
                                *timestamp,
                                &mut payload_producer2,
                                payload_length,
                                &write_capability,
                                &subspace_secret,
                            )
                            .await,
                    ) {
                        (
                            Err(CreateEntryError::IncorrectPayloadLength),
                            Err(CreateEntryError::IncorrectPayloadLength),
                        ) => { /* yay */ }
                        (Err(CreateEntryError::ProducerError(_)), _)
                        | (_, Err(CreateEntryError::ProducerError(_))) => {
                            unreachable!("infallible")
                        }
                        (Err(CreateEntryError::StoreError(err)), _) => {
                            panic!("Encountered a StoreError while testing stores:\n{err:?}")
                        }
                        (_, Err(CreateEntryError::StoreError(err))) => {
                            panic!("Encountered a StoreError while testing stores:\n{err:?}")
                        }
                        (
                            Err(CreateEntryError::AuthorisationTokenError),
                            Err(CreateEntryError::AuthorisationTokenError),
                        ) => { /* yay */ }
                        (Err(err1), Err(err2)) => {
                            panic!("Got mismatching store errors:\n{err1:?}\n{err2:?}")
                        }
                        (Ok(ok), Err(err)) => panic!(
                            "First store returned an Ok, second store an Err:\n{ok:?}\n{err:?}"
                        ),
                        (Err(err), Ok(ok)) => panic!(
                            "First store returned an Err, second store an Ok:\n{ok:?}\n{err:?}"
                        ),
                        (Ok(yay1), Ok(yay2)) => assert_eq!(
                            yay1, yay2,
                            "Called create_entry_nondestructive on two stores and both returned Ok values, but non-equal ones.\n{yay1:?}\n{yay2:?}"
                        ),
                    }
                } else {
                    match (
                        store1
                            .create_entry(
                                &namespace_id,
                                &subspace_id,
                                path,
                                *timestamp,
                                &mut payload_producer1,
                                payload_length,
                                &write_capability,
                                &subspace_secret,
                            )
                            .await,
                        store2
                            .create_entry(
                                &namespace_id,
                                &subspace_id,
                                path,
                                *timestamp,
                                &mut payload_producer2,
                                payload_length,
                                &write_capability,
                                &subspace_secret,
                            )
                            .await,
                    ) {
                        (
                            Err(CreateEntryError::IncorrectPayloadLength),
                            Err(CreateEntryError::IncorrectPayloadLength),
                        ) => { /* yay */ }
                        (Err(CreateEntryError::ProducerError(_)), _)
                        | (_, Err(CreateEntryError::ProducerError(_))) => {
                            unreachable!("infallible")
                        }
                        (Err(CreateEntryError::StoreError(err)), _) => {
                            panic!("Encountered a StoreError while testing stores:\n{err:?}")
                        }
                        (_, Err(CreateEntryError::StoreError(err))) => {
                            panic!("Encountered a StoreError while testing stores:\n{err:?}")
                        }
                        (
                            Err(CreateEntryError::AuthorisationTokenError),
                            Err(CreateEntryError::AuthorisationTokenError),
                        ) => { /* yay */ }
                        (Err(err1), Err(err2)) => {
                            panic!("Got mismatching store errors:\n{err1:?}\n{err2:?}")
                        }
                        (Ok(ok), Err(err)) => panic!(
                            "First store returned an Ok, second store an Err:\n{ok:?}\n{err:?}"
                        ),
                        (Err(err), Ok(ok)) => panic!(
                            "First store returned an Err, second store an Ok:\n{ok:?}\n{err:?}"
                        ),
                        (Ok(yay1), Ok(yay2)) => assert_eq!(
                            yay1, yay2,
                            "Called create_entry on two stores and both returned Ok values, but non-equal ones.\n{yay1:?}\n{yay2:?}"
                        ),
                    }
                }
            }
            StoreOp::InsertEntry {
                namespace,
                subspace,
                path,
                timestamp,
                payload,
                insert_with_payload,
                use_correct_length,
                use_correct_digest,
            } => {
                let namespace_id = namespace.id();

                let subspace_id = subspace.id();

                let payload_data = payload.clone().data();

                let payload_length = if *use_correct_length {
                    payload.len() as u64
                } else {
                    17
                };
                let payload_digest = if *use_correct_digest {
                    payload.digest()
                } else {
                    PayloadDigest::from([17; 32])
                };

                let entry: Entry = Entry::builder()
                    .namespace_id(namespace_id.clone())
                    .subspace_id(subspace_id.clone())
                    .path(path.clone())
                    .timestamp(*timestamp)
                    .payload_digest(payload_digest)
                    .payload_length(payload_length)
                    .build()
                    .unwrap();

                let write_capability = write_cap(namespace, &subspace_id);
                let subspace_secret = subspace.secret();

                let entry = entry
                    .into_authorised_entry(&write_capability, &subspace_secret)
                    .unwrap();

                if *insert_with_payload {
                    let mut payload_producer1 = clone_from_owned_slice(payload_data.clone());
                    let mut payload_producer2 = clone_from_owned_slice(payload_data);

                    match (
                        store1
                            .insert_entry_with_payload(
                                entry.clone(),
                                &mut payload_producer1,
                                payload_length,
                            )
                            .await,
                        store2
                            .insert_entry_with_payload(
                                entry.clone(),
                                &mut payload_producer2,
                                payload_length,
                            )
                            .await,
                    ) {
                        (
                            Err(InsertEntryWithPayloadError::IncorrectPayloadLength),
                            Err(InsertEntryWithPayloadError::IncorrectPayloadLength),
                        ) => { /* yay */ }
                        (Err(InsertEntryWithPayloadError::ProducerError(_)), _)
                        | (_, Err(InsertEntryWithPayloadError::ProducerError(_))) => {
                            unreachable!("infallible")
                        }
                        (Err(InsertEntryWithPayloadError::StoreError(err)), _) => {
                            panic!("Encountered a StoreError while testing stores:\n{err:?}")
                        }
                        (_, Err(InsertEntryWithPayloadError::StoreError(err))) => {
                            panic!("Encountered a StoreError while testing stores:\n{err:?}")
                        }
                        (
                            Err(InsertEntryWithPayloadError::IncorrectPayloadDigest),
                            Err(InsertEntryWithPayloadError::IncorrectPayloadDigest),
                        ) => { /* yay */ }
                        (Err(err1), Err(err2)) => {
                            panic!("Got mismatching store errors:\n{err1:?}\n{err2:?}")
                        }
                        (Ok(ok), Err(err)) => panic!(
                            "First store returned an Ok, second store an Err:\n{ok:?}\n{err:?}"
                        ),
                        (Err(err), Ok(ok)) => panic!(
                            "First store returned an Err, second store an Ok:\n{ok:?}\n{err:?}"
                        ),
                        (Ok(yay1), Ok(yay2)) => assert_eq!(
                            yay1, yay2,
                            "Called insert_entry_with_payload on two stores and both returned Ok values, but non-equal ones.\n{yay1:?}\n{yay2:?}"
                        ),
                    }
                } else {
                    match (
                        store1.insert_entry(entry.clone()).await,
                        store2.insert_entry(entry.clone()).await,
                    ) {
                        (Err(err1), Err(err2)) => {
                            panic!("Got internal store errors:\n{err1:?}\n{err2:?}")
                        }
                        (Ok(ok), Err(err)) => panic!(
                            "First store returned an Ok, second store an Err:\n{ok:?}\n{err:?}"
                        ),
                        (Err(err), Ok(ok)) => panic!(
                            "First store returned an Err, second store an Ok:\n{ok:?}\n{err:?}"
                        ),
                        (Ok(yay1), Ok(yay2)) => assert_eq!(
                            yay1, yay2,
                            "Called insert_entry on two stores and both returned Ok values, but non-equal ones.\n{yay1:?}\n{yay2:?}"
                        ),
                    }
                }
            }
            StoreOp::ForgetEntry {
                namespace,
                subspace,
                path,
                payload,
            } => {
                let namespace_id = namespace.id();
                let subspace_id = subspace.id();
                let payload_digest = payload.clone().map(|payload| payload.digest());

                let key = (subspace_id.clone(), path.clone());

                match (
                    store1
                        .forget_entry(&namespace_id, &key, payload_digest.clone())
                        .await,
                    store2
                        .forget_entry(&namespace_id, &key, payload_digest.clone())
                        .await,
                ) {
                    (Err(err1), Err(err2)) => {
                        panic!("Got internal store errors:\n{err1:?}\n{err2:?}")
                    }
                    (Ok(ok), Err(err)) => {
                        panic!("First store returned an Ok, second store an Err:\n{ok:?}\n{err:?}")
                    }
                    (Err(err), Ok(ok)) => {
                        panic!("First store returned an Err, second store an Ok:\n{ok:?}\n{err:?}")
                    }
                    (Ok(yay1), Ok(yay2)) => assert_eq!(
                        yay1, yay2,
                        "Called forget_entry on two stores and both returned Ok values, but non-equal ones.\n{yay1:?}\n{yay2:?}"
                    ),
                }
            }
            StoreOp::ForgetArea { namespace, area } => {
                let namespace_id = namespace.id();

                match (
                    store1.forget_area(&namespace_id, area).await,
                    store2.forget_area(&namespace_id, area).await,
                ) {
                    (Err(err1), Err(err2)) => {
                        panic!("Got internal store errors:\n{err1:?}\n{err2:?}")
                    }
                    (Ok(ok), Err(err)) => {
                        panic!("First store returned an Ok, second store an Err:\n{ok:?}\n{err:?}")
                    }
                    (Err(err), Ok(ok)) => {
                        panic!("First store returned an Err, second store an Ok:\n{ok:?}\n{err:?}")
                    }
                    (Ok(yay1), Ok(yay2)) => assert_eq!(
                        yay1, yay2,
                        "Called forget_area on two stores and both returned Ok values, but non-equal ones.\n{yay1:?}\n{yay2:?}"
                    ),
                }
            }
            StoreOp::ForgetNamespace { namespace } => {
                let namespace_id = namespace.id();

                match (
                    store1.forget_namespace(&namespace_id).await,
                    store2.forget_namespace(&namespace_id).await,
                ) {
                    (Err(err1), Err(err2)) => {
                        panic!("Got internal store errors:\n{err1:?}\n{err2:?}")
                    }
                    (Ok(ok), Err(err)) => {
                        panic!("First store returned an Ok, second store an Err:\n{ok:?}\n{err:?}")
                    }
                    (Err(err), Ok(ok)) => {
                        panic!("First store returned an Err, second store an Ok:\n{ok:?}\n{err:?}")
                    }
                    (Ok(yay1), Ok(yay2)) => assert_eq!(
                        yay1, yay2,
                        "Called forget_namespace on two stores and both returned Ok values, but non-equal ones.\n{yay1:?}\n{yay2:?}"
                    ),
                }
            }
            StoreOp::GetEntry {
                namespace,
                subspace,
                path,
                payload,
            } => {
                let namespace_id = namespace.id();
                let subspace_id = subspace.id();
                let payload_digest = payload.clone().map(|payload| payload.digest());

                let key = (subspace_id.clone(), path.clone());

                match (
                    store1
                        .get_entry(&namespace_id, &key, payload_digest.clone())
                        .await,
                    store2
                        .get_entry(&namespace_id, &key, payload_digest.clone())
                        .await,
                ) {
                    (Err(err1), Err(err2)) => {
                        panic!("Got internal store errors:\n{err1:?}\n{err2:?}")
                    }
                    (Ok(ok), Err(err)) => {
                        panic!("First store returned an Ok, second store an Err:\n{ok:?}\n{err:?}")
                    }
                    (Err(err), Ok(ok)) => {
                        panic!("First store returned an Err, second store an Ok:\n{ok:?}\n{err:?}")
                    }
                    (Ok(yay1), Ok(yay2)) => assert_eq!(
                        yay1, yay2,
                        "Called get_entry on two stores and both returned Ok values, but non-equal ones.\n{yay1:?}\n{yay2:?}"
                    ),
                }
            }
            StoreOp::GetEntryAndPayloadSlice {
                namespace,
                subspace,
                path,
                payload,
                start,
                length,
            } => {
                let namespace_id = namespace.id();
                let subspace_id = subspace.id();
                let payload_digest = payload.clone().map(|payload| payload.digest());

                let key = (subspace_id.clone(), path.clone());

                let mut arr1 = [17u8; 128];
                let mut arr2 = [17u8; 128];

                let mut c1 = (&mut arr1).into_consumer();
                let mut c2 = (&mut arr2).into_consumer();

                match (
                    store1
                        .get_entry_and_payload_slice(
                            &namespace_id,
                            &key,
                            payload_digest.clone(),
                            *start,
                            *length,
                            &mut c1,
                        )
                        .await,
                    store2
                        .get_entry_and_payload_slice(
                            &namespace_id,
                            &key,
                            payload_digest.clone(),
                            *start,
                            *length,
                            &mut c2,
                        )
                        .await,
                ) {
                    (
                        Err(StoreOrConsumerError::ConsumerError(err1)),
                        Err(StoreOrConsumerError::ConsumerError(err2)),
                    ) => {
                        assert_eq!(err1, err2);
                    }
                    (Err(err1), Err(err2)) => {
                        panic!("Got internal store errors:\n{err1:?}\n{err2:?}")
                    }
                    (Ok(ok), Err(err)) => {
                        panic!("First store returned an Ok, second store an Err:\n{ok:?}\n{err:?}")
                    }
                    (Err(err), Ok(ok)) => {
                        panic!("First store returned an Err, second store an Ok:\n{ok:?}\n{err:?}")
                    }
                    (Ok(yay1), Ok(yay2)) => {
                        assert_eq!(
                            yay1, yay2,
                            "Called get_entry_and_payload_slice on two stores and both returned Ok values, but non-equal ones.\n{yay1:?}\n{yay2:?}"
                        );
                        assert_eq!(
                            arr1, arr2,
                            "Called get_entry_and_payload_slice, got two equal Ok returns, but the arrays into which the payload slices where written (both storing all 17s initially) were not equal."
                        );
                    }
                }
            }
            StoreOp::GetPayloadSlice {
                namespace,
                subspace,
                path,
                payload,
                start,
                length,
            } => {
                let namespace_id = namespace.id();
                let subspace_id = subspace.id();
                let payload_digest = payload.clone().map(|payload| payload.digest());

                let key = (subspace_id.clone(), path.clone());

                let mut arr1 = [17u8; 128];
                let mut arr2 = [17u8; 128];

                let mut c1 = (&mut arr1).into_consumer();
                let mut c2 = (&mut arr2).into_consumer();

                match (
                    store1
                        .get_payload_slice(
                            &namespace_id,
                            &key,
                            payload_digest.clone(),
                            *start,
                            *length,
                            &mut c1,
                        )
                        .await,
                    store2
                        .get_payload_slice(
                            &namespace_id,
                            &key,
                            payload_digest.clone(),
                            *start,
                            *length,
                            &mut c2,
                        )
                        .await,
                ) {
                    (
                        Err(GetPayloadSliceError::ConsumerError(err1)),
                        Err(GetPayloadSliceError::ConsumerError(err2)),
                    ) => {
                        assert_eq!(err1, err2);
                    }
                    (
                        Err(GetPayloadSliceError::NoSuchEntry),
                        Err(GetPayloadSliceError::NoSuchEntry),
                    ) => {
                        // yay
                    }
                    (Err(err1), Err(err2)) => {
                        panic!("Got internal store errors:\n{err1:?}\n{err2:?}")
                    }
                    (Ok(ok), Err(err)) => {
                        panic!("First store returned an Ok, second store an Err:\n{ok:?}\n{err:?}")
                    }
                    (Err(err), Ok(ok)) => {
                        panic!("First store returned an Err, second store an Ok:\n{ok:?}\n{err:?}")
                    }
                    (Ok(yay1), Ok(yay2)) => {
                        assert_eq!(
                            yay1, yay2,
                            "Called get_payload_slice on two stores and both returned Ok values, but non-equal ones.\n{yay1:?}\n{yay2:?}"
                        );
                        assert_eq!(
                            arr1, arr2,
                            "Called get_payload_slice, got two equal Ok returns, but the arrays into which the payload slices where written (both storing all 17s initially) were not equal."
                        );
                    }
                }
            }
            StoreOp::Flush => {
                store1.flush().await.unwrap();
                store2.flush().await.unwrap();
            }
            StoreOp::GetArea { namespace, area } => {
                let namespace_id = namespace.id();

                let mut vec1 = vec![];
                let mut vec2 = vec![];

                let mut c1 = (&mut vec1).into_consumer();
                let mut c2 = (&mut vec2).into_consumer();

                match (
                    store1.get_area(&namespace_id, area, &mut c1).await,
                    store1.get_area(&namespace_id, area, &mut c2).await,
                ) {
                    (Err(StoreOrConsumerError::StoreError(err)), _) => {
                        panic!("Encountered a StoreError while testing stores:\n{err:?}")
                    }
                    (_, Err(StoreOrConsumerError::StoreError(err))) => {
                        panic!("Encountered a StoreError while testing stores:\n{err:?}")
                    }
                    (
                        Err(StoreOrConsumerError::ConsumerError(err1)),
                        Err(StoreOrConsumerError::ConsumerError(err2)),
                    ) => {
                        assert_eq!(err1, err2);
                    }
                    (Ok(ok), Err(err)) => {
                        panic!("First store returned an Ok, second store an Err:\n{ok:?}\n{err:?}")
                    }
                    (Err(err), Ok(ok)) => {
                        panic!("First store returned an Err, second store an Ok:\n{ok:?}\n{err:?}")
                    }
                    (Ok(yay1), Ok(yay2)) => {
                        assert_eq!(
                            yay1, yay2,
                            "Called get_area on two stores and both returned Ok values, but non-equal ones.\n{yay1:?}\n{yay2:?}"
                        );
                        assert_eq!(
                            vec1, vec2,
                            "Called get_area, got two equal Ok returns, but the vecs into which the payload slices where written were not equal."
                        );
                    }
                }
            }
            StoreOp::LengthOfPayloadPrefix {
                namespace,
                subspace,
                path,
                payload,
            } => {
                let namespace_id = namespace.id();
                let subspace_id = subspace.id();
                let payload_digest = payload.clone().map(|payload| payload.digest());

                let key = (subspace_id.clone(), path.clone());

                match (
                    store1
                        .length_of_payload_prefix(&namespace_id, &key, payload_digest.clone())
                        .await,
                    store2
                        .length_of_payload_prefix(&namespace_id, &key, payload_digest.clone())
                        .await,
                ) {
                    (Err(err1), Err(err2)) => {
                        panic!("Got internal store errors:\n{err1:?}\n{err2:?}")
                    }
                    (Ok(ok), Err(err)) => {
                        panic!("First store returned an Ok, second store an Err:\n{ok:?}\n{err:?}")
                    }
                    (Err(err), Ok(ok)) => {
                        panic!("First store returned an Err, second store an Ok:\n{ok:?}\n{err:?}")
                    }
                    (Ok(yay1), Ok(yay2)) => assert_eq!(
                        yay1, yay2,
                        "Called length_of_payload_prefix on two stores and both returned Ok values, but non-equal ones.\n{yay1:?}\n{yay2:?}"
                    ),
                }
            }
            StoreOp::GetPrefixStreamResumptionInfo {
                namespace,
                subspace,
                path,
                payload,
            } => {
                let namespace_id = namespace.id();
                let subspace_id = subspace.id();
                let payload_digest = payload.clone().map(|payload| payload.digest());

                let key = (subspace_id.clone(), path.clone());

                match (
                    store1
                        .prefix_stream_resumption_info(&namespace_id, &key, payload_digest.clone())
                        .await,
                    store2
                        .prefix_stream_resumption_info(&namespace_id, &key, payload_digest.clone())
                        .await,
                ) {
                    (Err(err1), Err(err2)) => {
                        panic!("Got internal store errors:\n{err1:?}\n{err2:?}")
                    }
                    (Ok(ok), Err(err)) => {
                        panic!("First store returned an Ok, second store an Err:\n{ok:?}\n{err:?}")
                    }
                    (Err(err), Ok(ok)) => {
                        panic!("First store returned an Err, second store an Ok:\n{ok:?}\n{err:?}")
                    }
                    (Ok(yay1), Ok(yay2)) => assert_eq!(
                        yay1, yay2,
                        "Called prefix_stream_resumption_info on two stores and both returned Ok values, but non-equal ones.\n{yay1:?}\n{yay2:?}"
                    ),
                }
            }
            StoreOp::GetVerifiableStream {
                namespace,
                subspace,
                path,
                payload,
                start,
                length,
                stream_options,
                c,
            } => {
                let namespace_id = namespace.id();
                let subspace_id = subspace.id();
                let payload_digest = payload.clone().map(|payload| payload.digest());

                let key = (subspace_id.clone(), path.clone());
                let mut c1 = c.clone();
                let mut c2 = c.clone();

                match (
                    store1
                        .get_verifiable_stream(
                            &namespace_id,
                            &key,
                            payload_digest.clone(),
                            *start,
                            *length,
                            *stream_options,
                            &mut c1,
                        )
                        .await,
                    store2
                        .get_verifiable_stream(
                            &namespace_id,
                            &key,
                            payload_digest.clone(),
                            *start,
                            *length,
                            *stream_options,
                            &mut c2,
                        )
                        .await,
                ) {
                    (
                        Err(GetVerifiableStreamError::NoSuchEntry),
                        Err(GetVerifiableStreamError::NoSuchEntry),
                    ) => { /* yay */ }
                    (Err(err1), Err(err2)) => {
                        panic!("Got internal store errors:\n{err1:?}\n{err2:?}")
                    }
                    (Ok(ok), Err(err)) => {
                        panic!("First store returned an Ok, second store an Err:\n{ok:?}\n{err:?}")
                    }
                    (Err(err), Ok(ok)) => {
                        panic!("First store returned an Err, second store an Ok:\n{ok:?}\n{err:?}")
                    }
                    (Ok(yay1), Ok(yay2)) => {
                        assert_eq!(
                            yay1, yay2,
                            "Called get_verifiable_stream on two stores and both returned Ok values, but non-equal ones.\n{yay1:?}\n{yay2:?}"
                        );
                        assert_eq!(
                            c1.as_slice(),
                            c2.as_slice(),
                            "Called get_verifiable_stream, got two equal Ok returns, but the written verifiable stream data were not equal."
                        );
                    }
                }
            } // c: TestConsumer<u8, (), u16>,
              // start: ChunkIndex,
              // length: ChunkCount,
              // stream_options: SliceStreamingOptions,
        }
    }

    // for op in ops.iter() {
    //     match op {
    //         StoreOp::IngestEntry {
    //             authorised_entry,
    //             prevent_pruning,
    //             origin,
    //         } => {
    //             if authorised_entry.entry().namespace_id() != namespace_id {
    //                 continue;
    //             } else {
    //                 match (store1.ingest_entry(authorised_entry.clone(), *prevent_pruning, *origin).await, store2.ingest_entry(authorised_entry.clone(), *prevent_pruning, *origin).await) {
    //                     (Ok(yay1), Ok(yay2)) => assert_eq!(yay1, yay2),
    //                     (Err(EntryIngestionError::PruningPrevented), Err(EntryIngestionError::PruningPrevented))   => continue,
    //                     (Err(EntryIngestionError::OperationsError(_)), Err(EntryIngestionError::OperationsError(_))) => {
    //                         panic!("AppendPayload: Producer failed, which indicates the two stores failed in different ways at the same time.")
    //                     }
    //                     (res1, res2) => panic!("IngestEntry: non-equivalent behaviour.\n\nStore 1: {:?}\n\nStore 2: {:?}", res1, res2),
    //                 }
    //             }
    //         }
    //         StoreOp::AppendPayload {
    //             subspace,
    //             path,
    //             expected_digest,
    //             data,
    //         } => {
    //             let mut payload_1 = FromSlice::new(data);
    //             let mut payload_2 = FromSlice::new(data);

    //             let res_1 = store1
    //                 .append_payload(
    //                     subspace,
    //                     path,
    //                     expected_digest.clone(),
    //                     None,
    //                     &mut payload_1,
    //                 )
    //                 .await;
    //             let res_2 = store2
    //                 .append_payload(
    //                     subspace,
    //                     path,
    //                     expected_digest.clone(),
    //                     None,
    //                     &mut payload_2,
    //                 )
    //                 .await;

    //             match (res_1, res_2) {
    //                 (Ok(success_1), Ok(success_2)) => assert_eq!(success_1, success_2),
    //                 (Err(PayloadAppendError::NoSuchEntry), Err(PayloadAppendError::NoSuchEntry)) |(Err(PayloadAppendError::DigestMismatch), Err(PayloadAppendError::DigestMismatch)) | (Err(PayloadAppendError::TooManyBytes), Err(PayloadAppendError::TooManyBytes)) | (Err(PayloadAppendError::WrongEntry), Err(PayloadAppendError::WrongEntry)) => continue,
    //                 (Err(PayloadAppendError::OperationError(_)), Err(PayloadAppendError::OperationError(_))) => panic!("AppendPayload: Producer failed, which indicates the two stores failed in different ways at the same time."),
    //                 (res1, res2) => panic!("AppendPayload: non-equivalent behaviour.\n\nStore 1: {:?}\n\nStore 2: {:?}", res1, res2),
    //             }
    //         }
    //         StoreOp::ForgetEntry {
    //             subspace_id,
    //             path,
    //             expected_digest,
    //         } => {
    //             match (
    //                 store1
    //                     .forget_entry(subspace_id, path, expected_digest.clone())
    //                     .await,
    //                 store2
    //                     .forget_entry(subspace_id, path, expected_digest.clone())
    //                     .await,
    //             ) {
    //                 (Ok(()), Ok(())) => {}
    //                 (Err(ForgetEntryError::WrongEntry), Err(ForgetEntryError::WrongEntry)) => continue,
    //                 (Err(ForgetEntryError::OperationError(_)), Err(ForgetEntryError::OperationError(_))) =>   panic!("ForgetEntry: Two stores happened to fail at the same time in different ways."),
    //                 (res1, res2) => panic!(
    //                     "ForgetEntry: non-equivalent behaviour.\n\nStore 1: {:?}\n\nStore 2: {:?}",
    //                     res1, res2
    //                 ),
    //             }
    //         }
    //         StoreOp::ForgetArea { area, protected } => {
    //             match (
    //                 store1.forget_area(area, protected.as_ref()).await,
    //                 store2.forget_area(area, protected.as_ref()).await,
    //             ) {
    //                 (Ok(forgotten1), Ok(forgotten2)) => assert_eq!(forgotten1, forgotten2),
    //                 (Err(_), Err(_)) => {
    //                     panic!("ForgetArea: Two stores happened to fail at the same time in different ways.")
    //                 }
    //                 (res1, res2) => panic!(
    //                     "ForgetArea: non-equivalent behaviour.\n\nStore 1: {:?}\n\nStore 2: {:?}",
    //                     res1, res2
    //                 ),
    //             }
    //         }
    //         StoreOp::ForgetPayload {
    //             subspace_id,
    //             path,
    //             expected_digest,
    //         } => {
    //             match (
    //                 store1
    //                     .forget_payload(subspace_id, path, expected_digest.clone())
    //                     .await,
    //                 store2
    //                     .forget_payload(subspace_id, path, expected_digest.clone())
    //                     .await,
    //             ) {
    //                 (Ok(()), Ok(())) => {}
    //                 (Err(ForgetPayloadError::WrongEntry), Err(ForgetPayloadError::WrongEntry)) | (Err(ForgetPayloadError::NoSuchEntry), Err(ForgetPayloadError::NoSuchEntry)) => continue,
    //                 (Err(ForgetPayloadError::OperationError(_)), Err(ForgetPayloadError::OperationError(_))) => {
    //                     panic!("ForgetPayload: Two stores happened to fail at the same time in different ways.")
    //                 }
    //                 (res1, res2) => panic!(
    //                     "ForgetPayload: non-equivalent behaviour.\n\nStore 1: {:?}\n\nStore 2: {:?}",
    //                     res1, res2
    //                 ),
    //             }
    //         }
    //         StoreOp::ForgetAreaPayloads { area, protected } => {
    //             match (
    //                 store1.forget_area_payloads(area, protected.as_ref()).await,
    //                 store2.forget_area_payloads(area, protected.as_ref()).await,
    //             ) {
    //                 (Ok(forgotten1), Ok(forgotten2)) => assert_eq!(forgotten1, forgotten2),
    //              (res1, res2) => panic!(
    //                  "ForgetAreaPayloads: non-equivalent behaviour.\n\nStore 1: {:?}\n\nStore 2: {:?}",
    //                  res1, res2
    //              ),
    //             }
    //         }
    //         StoreOp::GetPayload {
    //             subspace,
    //             path,
    //             offset,
    //             expected_digest,
    //         } => {
    //             match (
    //                 store1.clone()
    //                     .payload(subspace.clone(), path.clone(), *offset, expected_digest.clone())
    //                     .await,
    //                 store2.clone()
    //                     .payload(subspace.clone(), path.clone(), *offset, expected_digest.clone())
    //                     .await,
    //             ) {
    //                 (Ok(Payload::Complete(mut producer1)), Ok(Payload::Complete(mut producer2))) | (Ok(Payload::Incomplete(mut producer1)), Ok(Payload::Incomplete(mut producer2))) => loop {
    //                     match (producer1.produce().await, producer2.produce().await) {
    //                         (Ok(Either::Left(item1)), Ok(Either::Left(item2))) => {
    //                             assert_eq!(item1, item2)
    //                         }
    //                         (Ok(Either::Right(())), Ok(Either::Right(()))) => {
    //                             break;
    //                         }
    //                         (Err(_), Err(_)) => {
    //                             panic!("GetEntry: Two stores happened to fail at the same time in different ways.")
    //                         }
    //                         (_, _) => {
    //                             panic!("QueryArea: non-equivalent producer behaviour.")
    //                         }
    //                     }
    //                 },
    //                 (Err(PayloadError::WrongEntry), Err(PayloadError::WrongEntry)) | (Err(PayloadError::OutOfBounds), Err(PayloadError::OutOfBounds)) => continue,
    //                 (Err(PayloadError::OperationError(_)), Err(PayloadError::OperationError(_))) =>  panic!("Get Payload: Two stores happened to fail at the same time in different ways."),
    //                 // These are failing variants, but we don't use them because we can't print all of them
    //                 // (in particular, the bulk producers that could appear here don't have Debug on them)
    //                 (_, _) => panic!(
    //                     "GetPayload: non-equivalent behaviour.",
    //                 ),
    //             }
    //         }
    //         StoreOp::GetEntry {
    //             subspace_id,
    //             path,
    //             ignore,
    //         } => {
    //             match (
    //                 store1.entry(subspace_id, path, ignore.to_owned()).await,
    //                 store2.entry(subspace_id, path, ignore.to_owned()).await,
    //             ) {
    //                 (Ok(entry1), Ok(entry2)) => assert_eq!(entry1, entry2),
    //                 (res1, res2) => panic!(
    //                     "GetEntry: non-equivalent behaviour.\n\nStore 1: {:?}\n\nStore 2: {:?}",
    //                     res1, res2
    //                 ),
    //             }
    //         }
    //         StoreOp::QueryArea { area, ignore } => {
    //             let mut producer1 = store1.clone().query_area(area.clone(), ignore.to_owned());
    //             let mut producer2 = store2.clone().query_area(area.clone(), ignore.to_owned());

    //             let mut set1 =
    //                 HashSet::<LengthyAuthorisedEntry<MCL, MCC, MPL, N, S, PD, AT>>::new();
    //             let mut set2 =
    //                 HashSet::<LengthyAuthorisedEntry<MCL, MCC, MPL, N, S, PD, AT>>::new();

    //             loop {
    //                 match producer1.produce().await {
    //                     Ok(Either::Left(entry)) => {
    //                         set1.insert(entry);
    //                     }
    //                     Ok(Either::Right(_)) => break,
    //                     Err(_) => panic!("QueryArea: Store producer error"),
    //                 }
    //             }

    //             loop {
    //                 match producer2.produce().await {
    //                     Ok(Either::Left(entry)) => {
    //                         set2.insert(entry);
    //                     }
    //                     Ok(Either::Right(_)) => break,
    //                     Err(_) => panic!("QueryArea: Store producer error"),
    //                 }
    //             }

    //             assert_eq!(set1, set2)
    //         }
    //     }
    // }
}
