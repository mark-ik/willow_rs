//! Storage for Willow entries.
//!
//! This module provides traits for abstracting over concrete storage backends for [Willow stores](https://willowprotocol.org/specs/data-model/index.html#store), and a non-persistent, in-memory implementation of these traits — the [`MemoryStore`].

mod store;
pub use store::*;
mod persistent_store;
pub use persistent_store::*;

#[cfg(feature = "std")]
mod memory_store;
#[cfg(feature = "std")]
pub use memory_store::*;

