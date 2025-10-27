#![doc(html_logo_url = "https://willowprotocol.org/named_assets/willow_emblem_standalone.png")]
#![cfg_attr(not(feature = "std"), no_std)]

//! # Willow Data Model
//!
//! This crate implements the [Willow Data Model](https://willowprotocol.org/specs/data-model/), with plenty of generics to account for all the [data model parameters](https://willowprotocol.org/specs/data-model/index.html#willow_parameters).
//!
//! As an application developer, you likely do not need to interact with this crate explicitly — use the [`willow25`](https://crates.io/crates/willow25) crate instead, which wraps this crate with ready-to-use non-generic types. As a library author, this crate *is* the right place. Code library functions against the [`Entrylike`](entry::Entrylike) trait, and use `P: AsRef<willow_data_model::paths::Path>` for paths. This will allow your library to work with crates such as [`willow25`](https://crates.io/crates/willow25), but to also work for all users who go with different parameterisations of Willow.

pub mod paths;

pub mod entry;

mod timestamp;
pub use timestamp::Timestamp;

pub mod groupings;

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
    pub use super::groupings::*;
    pub use super::paths::*;
    pub use super::timestamp::Timestamp;
    pub use hifitime::prelude::*;
}
