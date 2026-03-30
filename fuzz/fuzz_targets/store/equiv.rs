#![no_main]

use std::path::Path;

use libfuzzer_sys::fuzz_target;

use willow_fuzz::store::*;
use willow25::storage::MemoryStore;
use willow25::storage::PersistentStore;

use std::fs::remove_dir_all;

fuzz_target!(|store_ops: Box<[StoreOp]>| {
    pollster::block_on(async {
        let mut store1 = MemoryStore::new();

        let mut store2 = PersistentStore::new("./fuzz_store/").unwrap();

        assert_store_equality(&mut store1, &mut store2, &store_ops).await;

        remove_dir_all("./fuzz_store/").unwrap();
    })
});
