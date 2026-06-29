#![no_main]

use libfuzzer_sys::fuzz_target;
use ufotofu::{prelude::*, queues::new_fixed};

use willow25::drop_format::SliceStreamProducer;

// Generate a SliceStreamProducer from a TestProducer, and check that bulk_overwrite_full_slice returns the correct value and performs the right side-effects compared "normal" production using a clone of the TestConsumer.

fuzz_target!(
    |data: (Vec<u8>, usize, Vec<BulkProducerOperation>, usize)| {
        pollster::block_on(async {
            let (mut sequence, mut buffer_size, ops, mut limit) = data;

            buffer_size = buffer_size.clamp(1, 4096);
            sequence = sequence[..sequence.len().min(4096)].to_vec();
            limit = limit.min(sequence.len());
            let control: TestProducer<u8, (), Infallible> = build_test_producer()
                .items(sequence.clone())
                .fin(())
                .build()
                .unwrap();

            let inner = control.clone().to_limit(limit);
            let mut producer = SliceStreamProducer::new(inner)
                .to_bulk_scrambled(new_fixed::<u8>(buffer_size), ops.clone());

            let mut control = SliceStreamProducer::new(control.to_limit(limit));
            assert!(producer.equals(&mut control).await);
        });
    }
);
