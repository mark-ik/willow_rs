use arbitrary::Arbitrary;
use bab_rs::generic::storage::verifiable_streaming::SliceStreamingOptions;
use ufotofu::prelude::*;
use ufotofu::producer::clone_from_owned_slice;
use willow25::{
    prelude::*,
    storage::{
        CreateEntryError, GetPayloadSliceError, GetVerifiableStreamError,
        InternalOrNoSuchEntryError, StoreOrConsumerError,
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
        nondestructive: bool,
    },
    InsertEntry {
        namespace: TestNamespace,
        subspace: TestSubspace,
        path: Path,
        timestamp: Timestamp,
        payload: TestPayload,
        // insert_with_payload: bool,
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
                nondestructive,
            } => {
                let namespace_id = namespace.id();

                let subspace_id = subspace.id();
                let subspace_secret = subspace.secret();

                let write_capability = write_cap(namespace, &subspace_id);

                let payload_data = payload.clone().data();

                let mut payload_producer1 = clone_from_owned_slice(payload_data.clone());
                let mut payload_producer2 = clone_from_owned_slice(payload_data.clone());
                let payload_length = payload.len();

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
                        (Ok(ok), Err(err)) => panic!(
                            "First store returned an Ok, second store an Err:\n{ok:?}\n{err:?}"
                        ),
                        (Err(err), Ok(ok)) => panic!(
                            "First store returned an Err, second store an Ok:\n{err:?}\n{ok:?}"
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
                        (Ok(ok), Err(err)) => panic!(
                            "First store returned an Ok, second store an Err:\n{ok:?}\n{err:?}"
                        ),
                        (Err(err), Ok(ok)) => panic!(
                            "First store returned an Err, second store an Ok:\n{err:?}\n{ok:?}"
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
                // insert_with_payload,
            } => {
                let namespace_id = namespace.id();

                let subspace_id = subspace.id();

                // let payload_data = payload.clone().data();

                let payload_length = payload.len();
                let payload_digest = payload.digest();

                let entry: Entry = Entry::builder()
                    .namespace_id(namespace_id.clone())
                    .subspace_id(subspace_id.clone())
                    .path(path.clone())
                    .timestamp(*timestamp)
                    .payload_digest(payload_digest)
                    .payload_length(payload_length)
                    .build();

                let write_capability = write_cap(namespace, &subspace_id);
                let subspace_secret = subspace.secret();

                let entry = entry
                    .into_authorised_entry(&write_capability, &subspace_secret)
                    .unwrap();

                // if *insert_with_payload {
                //     let mut payload_producer1 = clone_from_owned_slice(payload_data.clone());
                //     let mut payload_producer2 = clone_from_owned_slice(payload_data);

                //     match (
                //         store1
                //             .insert_entry_with_payload(
                //                 entry.clone(),
                //                 &mut payload_producer1,
                //                 payload_length,
                //             )
                //             .await,
                //         store2
                //             .insert_entry_with_payload(
                //                 entry.clone(),
                //                 &mut payload_producer2,
                //                 payload_length,
                //             )
                //             .await,
                //     ) {
                //         (Err(err), _) => {
                //             panic!("Encountered a StoreError while testing stores:\n{err:?}")
                //         }
                //         (_, Err(err)) => {
                //             panic!("Encountered a StoreError while testing stores:\n{err:?}")
                //         }
                //         (Ok(yay1), Ok(yay2)) => assert_eq!(
                //             yay1, yay2,
                //             "Called insert_entry_with_payload on two stores and both returned Ok values, but non-equal ones.\n{yay1:?}\n{yay2:?}"
                //         ),
                //     }
                // } else {
                match (
                    store1.insert_entry(entry.clone()).await,
                    store2.insert_entry(entry.clone()).await,
                ) {
                    (Err(err1), Err(err2)) => {
                        panic!("Got internal store errors:\n{err1:?}\n{err2:?}")
                    }
                    (Ok(ok), Err(err)) => {
                        panic!("First store returned an Ok, second store an Err:\n{ok:?}\n{err:?}")
                    }
                    (Err(err), Ok(ok)) => {
                        panic!("First store returned an Err, second store an Ok:\n{err:?}\n{ok:?}")
                    }
                    (Ok(yay1), Ok(yay2)) => assert_eq!(
                        yay1, yay2,
                        "Called insert_entry on two stores and both returned Ok values, but non-equal ones.\n{yay1:?}\n{yay2:?}"
                    ),
                }
                // }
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
                        panic!("First store returned an Err, second store an Ok:\n{err:?}\n{ok:?}")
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
                        panic!("First store returned an Err, second store an Ok:\n{err:?}\n{ok:?}")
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
                        panic!("First store returned an Err, second store an Ok:\n{err:?}\n{ok:?}")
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
                        panic!("First store returned an Err, second store an Ok:\n{err:?}\n{ok:?}")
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
                        panic!("First store returned an Err, second store an Ok:\n{err:?}\n{ok:?}")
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
                        panic!("First store returned an Err, second store an Ok:\n{err:?}\n{ok:?}")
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

                {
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
                            panic!(
                                "First store returned an Ok, second store an Err:\n{ok:?}\n{err:?}"
                            )
                        }
                        (Err(err), Ok(ok)) => {
                            panic!(
                                "First store returned an Err, second store an Ok:\n{err:?}\n{ok:?}"
                            )
                        }
                        (Ok(yay1), Ok(yay2)) => {
                            assert_eq!(
                                yay1, yay2,
                                "Called get_area on two stores and both returned Ok values, but non-equal ones.\n{yay1:?}\n{yay2:?}"
                            );
                        }
                    }
                }

                // This is reached only in the `(Ok, Ok)` case.
                // Have to move this here because of lifetime issues; `c1` and `c2` mutably borrow `vec1` and `vec2`.
                assert_eq!(
                    vec1, vec2,
                    "Called get_area, got two equal Ok returns, but the vecs into which the payload slices where written were not equal."
                );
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
                    (
                        Err(InternalOrNoSuchEntryError::NoSuchEntry),
                        Err(InternalOrNoSuchEntryError::NoSuchEntry),
                    ) => { /* yay */ }
                    (Err(err1), Err(err2)) => {
                        panic!("Got internal store errors:\n{err1:?}\n{err2:?}")
                    }
                    (Ok(ok), Err(err)) => {
                        panic!("First store returned an Ok, second store an Err:\n{ok:?}\n{err:?}")
                    }
                    (Err(err), Ok(ok)) => {
                        panic!("First store returned an Err, second store an Ok:\n{err:?}\n{ok:?}")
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
                    (
                        Err(InternalOrNoSuchEntryError::NoSuchEntry),
                        Err(InternalOrNoSuchEntryError::NoSuchEntry),
                    ) => { /* yay */ }
                    (Err(err1), Err(err2)) => {
                        panic!("Got internal store errors:\n{err1:?}\n{err2:?}")
                    }
                    (Ok(ok), Err(err)) => {
                        panic!("First store returned an Ok, second store an Err:\n{ok:?}\n{err:?}")
                    }
                    (Err(err), Ok(ok)) => {
                        panic!("First store returned an Err, second store an Ok:\n{err:?}\n{ok:?}")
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
                        panic!("First store returned an Err, second store an Ok:\n{err:?}\n{ok:?}")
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
            }
        }
    }
}

pub fn filter_ops(ops: &mut Vec<StoreOp>, keep_at_most: usize) {
    ops.retain(|op| {
        matches!(
            op,
            StoreOp::CreateEntry { .. }
                | StoreOp::InsertEntry { .. }
                | StoreOp::ForgetEntry { .. }
                | StoreOp::ForgetArea { .. }
                | StoreOp::ForgetNamespace { .. }
                | StoreOp::Flush
        )
    });
    ops.truncate(keep_at_most);
}

pub async fn build_store<I: IntoIterator<Item = StoreOp>, S: Store>(ops: I, store: &mut S) {
    for op in ops {
        match op {
            // TODO: Add an `async StoreOp::do<S: Store>(&self, &mut S)` method
            StoreOp::CreateEntry {
                namespace,
                subspace,
                path,
                timestamp,
                payload,
                nondestructive,
            } => {
                let write_capability = write_cap(&namespace, &subspace.id());
                let secret = subspace.secret();
                let payload_length = payload.len();
                let namespace_id = namespace.id();
                let subspace_id = subspace.id();
                let mut payload_producer = payload.data().into_producer();

                if nondestructive {
                    let _ = store
                        .create_entry_nondestructive(
                            &namespace_id,
                            &subspace_id,
                            &path,
                            timestamp,
                            &mut payload_producer,
                            payload_length,
                            &write_capability,
                            &secret,
                        )
                        .await;
                } else {
                    let _ = store
                        .create_entry(
                            &namespace.id(),
                            &subspace.id(),
                            &path,
                            timestamp,
                            &mut payload_producer,
                            payload_length,
                            &write_capability,
                            &secret,
                        )
                        .await;
                }
            }
            StoreOp::InsertEntry {
                namespace,
                subspace,
                path,
                timestamp,
                payload,
            } => {
                let namespace_id = namespace.id();

                let subspace_id = subspace.id();

                let payload_length = payload.len();
                let payload_digest = payload.digest();

                let entry: Entry = Entry::builder()
                    .namespace_id(namespace_id.clone())
                    .subspace_id(subspace_id.clone())
                    .path(path.clone())
                    .timestamp(timestamp)
                    .payload_digest(payload_digest)
                    .payload_length(payload_length)
                    .build();

                let write_capability = write_cap(&namespace, &subspace_id);
                let subspace_secret = subspace.secret();

                let entry = entry
                    .into_authorised_entry(&write_capability, &subspace_secret)
                    .unwrap();

                let _ = store.insert_entry(entry).await;
            }
            StoreOp::ForgetEntry {
                namespace,
                subspace,
                path,
                payload,
            } => {
                let _ = store
                    .forget_entry(
                        &namespace.id(),
                        &(subspace.id(), path),
                        payload.map(|p| p.digest()),
                    )
                    .await;
            }
            StoreOp::ForgetArea { namespace, area } => {
                let _ = store.forget_area(&namespace.id(), &area).await;
            }
            StoreOp::ForgetNamespace { namespace } => {
                let _ = store.forget_namespace(&namespace.id()).await;
            }
            StoreOp::Flush => {
                let _ = store.flush().await;
            }
            _ => {}
        }
    }
}
