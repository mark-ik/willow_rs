#![no_main]
use libfuzzer_sys::fuzz_target;

use willow25::prelude::*;

fuzz_target!(
    |data: (Option<SubspaceId>, Path, ReconciliationRange, Entry,)| {
        let (subspace, path, reconciliation_range, entry) = data;

        let area = Area::new(subspace.clone(), path.clone(), TimeRange::full());

        if let Ok(area_slice) = AreaSlice::try_new(subspace, path, reconciliation_range.clone())
            && area_slice.includes(&entry)
        {
            if !(area.includes(&entry) && reconciliation_range.includes(&entry)) {
                println!("\nEntry:");
                println!("\t{:?}", entry.subspace_id());
                println!("\t{:?}", entry.path());
                println!("\t{:?}", entry.timestamp());
                println!("\nArea:");
                println!("\t{:?}", area.subspace());
                println!("\t{:?}", area.path());
                println!("\t{:?}", area.times());
                println!("(included: {})", area.includes(&entry));
                println!("\nReconciliationRange:");
                println!("\tStart:\t{:?}", reconciliation_range.start());
                println!("\tEnd:\t{:?}", reconciliation_range.end());
                println!("(included: {})", reconciliation_range.includes(&entry));
                println!("\nAreaSlice:");
                println!("\t{:?}", area_slice.subspace());
                println!("\t{:?}", area_slice.path());
                println!(
                    "\tRange start:\t{:?}",
                    area_slice.reconciliation_range().start()
                );
                println!(
                    "\tRange end:\t{:?}",
                    area_slice.reconciliation_range().end()
                );
                println!("(included: {})", area_slice.includes(&entry));
            }
            assert!(area.includes(&entry));
            assert!(reconciliation_range.includes(&entry));
        }
    }
);
