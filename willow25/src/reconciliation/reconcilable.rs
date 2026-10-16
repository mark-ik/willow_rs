use super::{AreaSlice, ReconciliationRange};
use crate::prelude::*;
use alloc::borrow::Cow;
use order_theory::{GreatestElement, LeastElement};

// TODO: Trait describing groupings which can be recursively fingerprinted and split as AreaSlices for RBSR
pub trait Reconcilable {
    // Is this `Cow` a silly, premature optimisation? Most area-like things don't have an
    // appropriate structure to be AsRef<AreaSlice>, so they will have to construct owned
    // variants to determine fingerprint membership. For a native AreaSlice, though, we
    // can keep the original around without cloning to later do fun stuff like splitting
    // it.
    fn as_area_slice(&self) -> Cow<'_, AreaSlice>;
}

impl Reconcilable for Area {
    fn as_area_slice(&self) -> Cow<'_, AreaSlice> {
        let start_time = self.times().start().clone();
        let reconciliation_range = match self.times().end() {
            Some(end_time) => ReconciliationRange::new_closed(
                (start_time, Path::least(), SubspaceId::least()),
                (end_time.clone(), Path::greatest(), SubspaceId::greatest()),
            ),
            None => ReconciliationRange::new_open((start_time, Path::least(), SubspaceId::least())),
        };

        Cow::Owned(AreaSlice::new(
            self.subspace().cloned(),
            self.path().clone(),
            reconciliation_range,
        ))
    }
}

impl Reconcilable for AreaOfInterest {
    fn as_area_slice(&self) -> Cow<'_, AreaSlice> {
        self.area().as_area_slice()
    }
}

impl Reconcilable for AreaSlice {
    fn as_area_slice(&self) -> Cow<'_, AreaSlice> {
        Cow::Borrowed(&self)
    }
}

impl Reconcilable for SubspaceId {
    fn as_area_slice(&self) -> Cow<'_, AreaSlice> {
        // TODO:
        todo!()
    }
}

impl Reconcilable for Path {
    fn as_area_slice(&self) -> Cow<'_, AreaSlice> {
        todo!()
    }
}
