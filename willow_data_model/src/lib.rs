#![doc(html_logo_url = "https://willowprotocol.org/named_assets/willow_emblem_standalone.png")]
#![cfg_attr(not(feature = "std"), no_std)]

//! # Willow Data Model
//!
//! This crate implements the [Willow Data Model](https://willowprotocol.org/specs/data-model/).
//!
//! [TODO]
//!

pub mod paths;

pub mod entry;

mod timestamp;
pub use timestamp::Timestamp;

/// A “prelude” for crates using the `willow_data_model` crate.
///
/// This prelude is similar to the standard library’s prelude in that you’ll almost always want to import its entire contents, but unlike the standard library’s prelude you’ll have to do so manually:
///
/// `use willow_data_model::prelude::*;`
///
/// The prelude may grow over time.
pub mod prelude {
    pub use super::entry::{
        Entry, EntryBuilder, EntryBuilderError, Entrylike, EntrylikeExt, Keylike,
    };
    pub use super::paths::*;
    pub use super::timestamp::Timestamp;
    pub use hifitime::prelude::*;
}
