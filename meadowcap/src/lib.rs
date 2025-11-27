//! The [Meadowcap](https://willowprotocol.org/specs/meadowcap/) capability system.
//!
//! The capability types exposed at the crate root are always guaranteed to be [valid](https://willowprotocol.org/specs/meadowcap/index.html#cap_valid). If you need more low-level access (for example when deserialising a capability instead of building it up throuhg delegations), the [`raw`] module has you covered.

pub mod raw;

mod write_capability;
pub use write_capability::*;

mod read_capability;
pub use read_capability::*;

mod mc_authorisation_token;
pub use mc_authorisation_token::*;