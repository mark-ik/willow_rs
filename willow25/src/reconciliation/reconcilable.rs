use core::cmp::Ordering;

use super::{AreaSlice, ReconciliationRange};
use crate::{prelude::*, reconciliation::area_slice::ReconciliationIndex};
use alloc::borrow::Cow;
use order_theory::{GreatestElement, LeastElement};

/// A trait describing types which can be interpreted as an [`AreaSice`] to be recursively fingerprinted and split as part of [region-based set reconciliation](https://willowprotocol.org/specs/grouping-entries/index.html#area_slices) of a Willow [`Store`].
pub trait Reconcilable {
    // Is this `Cow` a silly, premature optimisation? Most area-like things don't have an
    // appropriate structure to be AsRef<AreaSlice>, so they will have to construct owned
    // variants to determine fingerprint membership. For a native AreaSlice, though, we
    // can keep the original around without cloning to later do fun stuff like splitting
    // it.
    /// Returns the smallest [`AreaSlice`] which contains every [`Entry`] referred to by `self`.
    fn as_area_slice(&self) -> Cow<'_, AreaSlice>;
}

impl Reconcilable for AreaSlice {
    fn as_area_slice(&self) -> Cow<'_, AreaSlice> {
        Cow::Borrowed(&self)
    }
}

impl Reconcilable for Area {
    fn as_area_slice(&self) -> Cow<'_, AreaSlice> {
        let start_time = self.times().start().clone();
        let reconciliation_range = match self.times().end() {
            Some(end_time) => ReconciliationRange::new_closed(
                (start_time, Path::least(), SubspaceId::least()).into(),
                (end_time.clone(), Path::greatest(), SubspaceId::greatest()).into(),
            ),
            None => ReconciliationRange::new_open(
                (start_time, Path::least(), SubspaceId::least()).into(),
            ),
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

impl Reconcilable for SubspaceId {
    fn as_area_slice(&self) -> Cow<'_, AreaSlice> {
        Cow::Owned(AreaSlice::new(
            Some(self.clone()),
            Path::new(),
            ReconciliationRange::default(),
        ))
    }
}

impl Reconcilable for Path {
    fn as_area_slice(&self) -> Cow<'_, AreaSlice> {
        Cow::Owned(AreaSlice::new(
            None,
            self.clone(),
            ReconciliationRange::default(),
        ))
    }
}

impl Reconcilable for TimeRange {
    fn as_area_slice(&self) -> Cow<'_, AreaSlice> {
        Cow::Owned(AreaSlice::new(None, Path::least(), self.clone().into()))
    }
}

/// A trait describing values which can be indexed in [reconciliation order](https://willowprotocol.org/specs/grouping-entries/index.html#reconciliation_order).
///
/// This is a reconciliation-specific extension trait automatically implemented for all types implementing [`Entrylike`].
pub trait ReconciliationOrdered: Entrylike {
    /// Returns the [`ReconciliationIndex`] composed of the [`Timestamp`], [`Path`], and [`SubspaceId`] of `self`.
    fn reconciliation_index(&self) -> ReconciliationIndex {
        (
            self.timestamp().clone(),
            self.path().clone(),
            self.subspace_id().clone(),
        )
            .into()
    }

    /// Compares `self` to another [`Entrylike`] value according to their [reconciliation order](https://willowprotocol.org/specs/grouping-entries/index.html#reconciliation_order).
    ///
    /// This is a [partial order](https://en.wikipedia.org/wiki/Partially_ordered_set) only in the sense that [`Entrylike`] values of differing [`NamespaceId`] are incomparable.
    /// For any two values corresponding to the same namespace, the order is total and the result of the comparison will be a [`Some`] variant.
    fn reconciliation_cmp<E: Entrylike>(&self, other: E) -> Option<Ordering> {
        if self.namespace_id() != other.namespace_id() {
            return None;
        }
        match self.timestamp().cmp(&other.timestamp()) {
            Ordering::Equal => (),
            ordering => {
                return Some(ordering);
            }
        }

        match self.path().cmp(other.path()) {
            Ordering::Equal => (),
            ordering => {
                return Some(ordering);
            }
        }

        Some(self.subspace_id().cmp(other.subspace_id()))
    }
}

impl<T: Entrylike> ReconciliationOrdered for T {}
