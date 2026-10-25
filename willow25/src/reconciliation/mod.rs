//! Tools for implementing [region-based set reconciliation (RBSR)](https://willowprotocol.org/specs/rbsr/index.html#region_based_set_reconciliation) of sets of Willow entries.
//!
//! Specifically, this module provides:
//!
//! - The [`AreaSlice`] and [`ReconciliationRange`] types, which describe fine-grained groupings of the entries in a [`Store`](crate::storage::Store).
//! - The [`LengthyAuthorisedEntry`] type, which is the type of entry to be synchronised between peers during RBSR.
//! - The [`Fingerprint`] type, whose values are are the result of (commutatively and associatively) hashing arbitary sets of [`LengthyAuthorisedEntries`](LengthyAuthorisedEntry).
//! - The [`Summary`] type, which annotates [`Fingerprint`] values with the number of [`LengthyAuthorisedEntries`](LengthyAuthorisedEntry) incorporated in the fingerprint value.
mod area_slice;
mod lengthy_authorised_entry;
mod reconcilable;
mod summary;

pub use area_slice::{AreaSlice, ReconciliationIndex, ReconciliationRange};
pub use lengthy_authorised_entry::LengthyAuthorisedEntry;
pub use reconcilable::{Reconcilable, ReconciliationOrdered};
pub use summary::{Fingerprint, Summary};

pub use summary::Monoid;
