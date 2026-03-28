#![no_main]

use libfuzzer_sys::fuzz_target;

use willow_fuzz::store::*;
use willow25::storage::MemoryStore;

fuzz_target!(|store_ops: Box<[StoreOp]>| {
    pollster::block_on(async {
        let mut store1 = MemoryStore::new();
        let mut store2 = MemoryStore::new(); // TODO change this to a persistent store.

        assert_store_equality(&mut store1, &mut store2, &store_ops).await;
    })
});
