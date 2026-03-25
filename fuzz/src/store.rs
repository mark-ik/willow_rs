use arbitrary::Arbitrary;
use willow25::{
    authorisation::McIngredients,
    entry::{NamespaceId, PayloadDigest, SubspaceId, SubspaceSecret, SubspaceSignature},
    paths::Path,
    storage::Store,
};

#[derive(Arbitrary, Debug)]
pub struct PayloadMode {
    // Use the correct digest if this is `None`.
    digest: Option<PayloadDigest>,
    // Usee the correct length if this is `None`.
    length: Option<u64>,
}

#[derive(Arbitrary, Debug)]
pub enum StoreOp {
    CreateEntry {
        namespace_id: NamespaceId,
        // If `None`, then uses the public key of the `authorising_keypair`.
        subspace_id: Option<SubspaceId>,
        path: Path,
        payload: Box<[u8]>,
        payload_mode: PayloadMode,
        authorising_keypair: SubspaceSecret,
        // If `None`, then computes the correct signature via the `authorising_keypair`.
        signature: Option<SubspaceSignature>,
    },
    // Old stuff below
    // IngestEntry {
    //     authorised_entry: AuthorisedEntry<MCL, MCC, MPL, N, S, PD, AT>,
    //     prevent_pruning: bool,
    //     origin: EntryOrigin,
    // },
    // AppendPayload {
    //     subspace: S,
    //     path: Path<MCL, MCC, MPL>,
    //     expected_digest: Option<PD>,
    //     data: Vec<u8>,
    // },
    // ForgetEntry {
    //     subspace_id: S,
    //     path: Path<MCL, MCC, MPL>,
    //     expected_digest: Option<PD>,
    // },
    // ForgetArea {
    //     area: Area<MCL, MCC, MPL, S>,
    //     protected: Option<Area<MCL, MCC, MPL, S>>,
    // },
    // ForgetPayload {
    //     subspace_id: S,
    //     path: Path<MCL, MCC, MPL>,
    //     expected_digest: Option<PD>,
    // },
    // ForgetAreaPayloads {
    //     area: Area<MCL, MCC, MPL, S>,
    //     protected: Option<Area<MCL, MCC, MPL, S>>,
    // },
    // GetPayload {
    //     subspace: S,
    //     path: Path<MCL, MCC, MPL>,
    //     offset: u64,
    //     expected_digest: Option<PD>,
    // },
    // GetEntry {
    //     subspace_id: S,
    //     path: Path<MCL, MCC, MPL>,
    //     ignore: QueryIgnoreParams,
    // },
    // QueryArea {
    //     area: Area<MCL, MCC, MPL, S>,
    //     ignore: QueryIgnoreParams,
    // },
}

/// Panics if and only if the two stores do not exhibit equivalent behaviour upon executing the given `ops`.
pub async fn check_store_equality<Store1, Store2>(store1: Store1, store2: Store2, ops: &[StoreOp])
where
    Store1: Store,
    Store2: Store,
    Store1::InternalError: std::fmt::Debug,
    Store2::InternalError: std::fmt::Debug,
{
    for op in ops.iter() {
        match op {
            StoreOp::CreateEntry {
                namespace_id,
                subspace_id,
                path,
                payload,
                payload_mode,
                authorising_keypair,
                signature,
            } => {
                //
                todo!();

                // namespace_id: NamespaceId,
                // // If `None`, then uses the public key of the `authorising_keypair`.
                // subspace_id: Option<SubspaceId>,
                // path: Path,
                // payload: Box<[u8]>,
                // authorising_keypair: SubspaceSecret,
                // // If `None`, then computes the correct signature via the `authorising_keypair`.
                // signature: Option<SubspaceSignature>,
            }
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
