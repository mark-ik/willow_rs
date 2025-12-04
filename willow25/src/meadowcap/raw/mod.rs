// //! Lower-level details of Meadowcap.
// //!
// //! In particular, this module allows working with capabilities that are not guaranteed to be [valid](https://willowprotocol.org/specs/meadowcap/index.html#cap_valid).
// use core::hash::Hash;

// use signature::Verifier;

// #[cfg(feature = "dev")]
// use arbitrary::Arbitrary;

// use ufotofu::codec_prelude::*;

// use crate::prelude::*;

// // mod possibly_valid_write_capability;
// // pub use possibly_valid_write_capability::*;

// // mod possibly_valid_read_capability;
// // pub use possibly_valid_read_capability::*;

// pub use meadowcap::raw::{AccessMode, InvalidCapability};

// wrapper! {
//     /// The information in a [communal capability](https://willowprotocol.org/specs/meadowcap/index.html#CommunalCapability) except for its [delegations](https://willowprotocol.org/specs/meadowcap/index.html#communal_cap_delegations).
//     ///
//     /// [TODO]
//     #[derive(PartialEq, Eq, PartialOrd, Ord, Clone, Hash)]
//     #[cfg_attr(feature = "dev", derive(Arbitrary))]
//     CommunalGenesis; meadowcap::raw::CommunalGenesis<NamespaceId, SubspaceId>
// }

// wrapper! {
//     /// The information in an [owned capability](https://willowprotocol.org/specs/meadowcap/index.html#OwnedCapability) except for its [delegations](https://willowprotocol.org/specs/meadowcap/index.html#owned_cap_delegations).
//     ///
//     /// [TODO]
//     #[derive(PartialEq, Eq, PartialOrd, Ord, Clone, Hash)]
//     #[cfg_attr(feature = "dev", derive(Arbitrary))]
//     OwnedGenesis; meadowcap::raw::OwnedGenesis<NamespaceId, NamespaceSignature, SubspaceId>
// }

// wrapper! {
//     /// The information in a capability except for its delegations.
//     ///
//     /// Selling England by the pound.
//     ///
//     /// [TODO]
//     #[derive(PartialEq, Eq, PartialOrd, Ord, Clone, Hash)]
//     #[cfg_attr(feature = "dev", derive(Arbitrary))]
//     Genesis; meadowcap::raw::Genesis<NamespaceId, NamespaceSignature, SubspaceId>
// }

// impl Genesis {
//     /// Returns the access mode of the capability.
//     ///
//     /// [TODO]
//     pub fn access_mode(&self) -> AccessMode {
//         self.0.access_mode()
//     }

//     /// Returns the namespace key of the capability.
//     ///
//     /// [TODO]
//     pub fn namespace_key(&self) -> &NamespaceId {
//         self.0.namespace_key()
//     }

//     /// Returns the user key of the capability.
//     ///
//     /// [TODO]
//     pub fn user_key(&self) -> &SubspaceId {
//         self.0.user_key()
//     }

//     /// Returns `true` if and only if this is the genesis of an owned capability.
//     ///
//     /// [TODO]
//     pub fn is_owned(&self) -> bool {
//         self.0.is_owned()
//     }

//     /// Returns whether the given area is contained in the [granted area](PossiblyValidWriteCapability::granted_area_ref) of this genesis.
//     ///
//     /// [TODO]
//     pub fn includes_area<const MCL: usize, const MCC: usize, const MPL: usize>(
//         &self,
//         area: &Area,
//     ) -> bool {
//         self.0.includes_area(area.into())
//     }

//     /// Returns whether this genesis is valid.
//     ///
//     /// [TODO]
//     pub fn is_valid(&self) -> bool {
//         self.0.is_valid()
//     }
// }

// /// The information describing a single delegation of a capability.
// ///
// /// [TODO]
// ///
// /// Specification: [communal](https://willowprotocol.org/specs/meadowcap/index.html#communal_cap_delegations) and [owned](https://willowprotocol.org/specs/meadowcap/index.html#owned_cap_delegations) (both are identical data types).
// #[derive(Clone, Debug, PartialEq, Eq, Hash)]
// #[cfg_attr(feature = "dev", derive(Arbitrary))]
// pub struct Delegation {
//     /// The area for which to bestow access rights.
//     pub area: Area,
//     /// The user to whom to bestow access rights.
//     pub user: SubspaceId,
//     /// A signature by the previous recipient of the capability, authorising the delegation.
//     pub signature: SubspaceId,
// }
