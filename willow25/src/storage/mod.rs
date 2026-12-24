//! Storage for Willow entries.
//!
//! This module provides traits for abstracting over concrete storage backends for [Willow stores](https://willowprotocol.org/specs/data-model/index.html#store), and it provides one concrete store implementation: a non-persistent, in-memory store ([`MemoryStore`]). This fork leaves out upstream's persistent store and the database under it.
//!
//! An overview of the different traits:
//!
//! - The [`Store`] trait provides the most basic functionality: inserting and querying entries.
//! - The [`PayloadPrefixStore`] can handle partial payloads: at all times, for every entry, it stores an arbitrary prefix of that entry's payload.

mod store;
pub use store::*;

mod payload_prefix_store;
pub use payload_prefix_store::*;

mod summarisable_store;
pub use summarisable_store::*;

mod splittable_store;
pub use splittable_store::*;

#[cfg(feature = "std")]
mod memory_store;
#[cfg(feature = "std")]
pub use memory_store::*;

