//! Storage for Willow entries.
//!
//! This module provides traits for abstracting over concrete storage backends for [Willow stores](https://willowprotocol.org/specs/data-model/index.html#store), and a non-persistent, in-memory implementation of these traits — the [`MemoryStore`].
//!
//! An overview of the different traits:
//!
//! - The [`Store`] trait provides the most basic functionality: inserting and querying entries.
//! - The [`PayloadPrefixStore`] can handle partial payloads: at all times, for every entry, it stores a prefix of that entry's payload.

mod store;
pub use store::*;
mod persistent_store;
pub use persistent_store::*;

mod payload_prefix_store;
pub use payload_prefix_store::*;

#[cfg(feature = "std")]
mod memory_store;
#[cfg(feature = "std")]
pub use memory_store::*;

