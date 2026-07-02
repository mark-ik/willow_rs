#![no_main]
use libfuzzer_sys::fuzz_target;

use willow_fuzz::store::*;
use willow25::storage::MemoryStore;
use willow25::storage::PersistentStore;

use std::fs::{exists, remove_dir_all};

fuzz_target!(|store_ops: Box<[StoreOp]>| {
    if exists("./fuzz_store/").unwrap() {
        remove_dir_all("./fuzz_store/").unwrap();
    }

    pollster::block_on(async {
        let mut store1 = MemoryStore::new();

        let mut store2 = PersistentStore::new("./fuzz_store/").await.unwrap();

        assert_store_equality(&mut store1, &mut store2, &store_ops).await;
    })
});
