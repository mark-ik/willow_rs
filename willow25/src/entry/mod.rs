//! Functionality around Willow [Entries](https://willowprotocol.org/specs/data-model/index.html#Entry).
//!
//! Entries are the metadata by which payload strings are identified in Willow — see the [`Entry`] struct for more information.
//!
//! Applications can construct concrete entries via [`EntryBuilders`](EntryBuilder). Code which merely needs to inspect entries should make use of the [`Entrylike`] trait, however. This trait describes exactly which information an entry provides, and lets code abstract over any *specific* representation (such as the [`Entry`] struct) of entries.
//!
//! This module further provides some concrete types for the different fields of entries: [`NamespaceId`] for the [namespace_id](https://willowprotocol.org/specs/data-model/index.html#entry_namespace_id), [`SubspaceId`] for the [subspace_id](https://willowprotocol.org/specs/data-model/index.html#entry_subspace_id), [`Timestamp`] for the [timestamp](https://willowprotocol.org/specs/data-model/index.html#entry_timestamp), and [`PayloadDigest`] for the [payload_digest](https://willowprotocol.org/specs/data-model/index.html#entry_payload_digest).
//!
//! ```
//! use willow25::prelude::*;
//! # #[cfg(feature = "std")] {
//!
//! // Create an entry for a specific payload, timestamped with the current time.
//! let entry = Entry::builder()
//!     .namespace_id([0; 32].into())
//!     .subspace_id([1; 32].into())
//!     .path(path!("/vacation/plan"))
//!     .now().expect("The std library should be able to give the current time")
//!     .payload(b"See many sights!")
//!     .build().unwrap();
//!
//! // Create a new entry based on the previous one, with greater timestamp and another payload.
//! let updated = Entry::prefilled_builder(&entry)
//!     .timestamp(entry.timestamp() + 5.minutes())
//!     .payload(b"See *all* the sights!")
//!     .build().unwrap();
//!
//! // Assert that the new entry would overwrite the old entry if both were inserted in a store.
//! assert!(updated.prunes(&entry));
//! # }
//! ```
use core::fmt;

#[cfg(feature = "dev")]
use arbitrary::Arbitrary;

use anyhash::{Hasher, HasherWrite};

use bab_rs::{William3Digest, William3Hasher};
pub use willow_data_model::Timestamp;

mod keylike;
pub use keylike::*;

mod entry;
pub use entry::*;

mod builder;
pub use builder::*;

/// The width of a [`NamespaceId`] in bytes: 32.
///
/// [Specification](https://macromania--macromania.deno.dev/specs/willow25/index.html#willow25_data_model)
pub const NAMESPACE_ID_WIDTH: usize = 32;

/// The width of a [`SubspaceId`] in bytes: 32.
///
/// [Specification](https://macromania--macromania.deno.dev/specs/willow25/index.html#willow25_data_model)
pub const SUBSPACE_ID_WIDTH: usize = 32;

/// The width of a [`PayloadDigest`] in bytes: 32.
///
/// [Specification](https://macromania--macromania.deno.dev/specs/willow25/index.html#willow25_data_model)
pub const PAYLOAD_DIGEST_WIDTH: usize = bab_rs::WIDTH;

/// The type of [NamespaceIds](https://willowprotocol.org/specs/data-model/index.html#NamespaceId) used by [Willow’25](https://macromania--macromania.deno.dev/specs/willow25/index.html#willow25_data_model).
///
/// This is a thin wrapper around `[u8; NAMESPACE_ID_WIDTH]`.
///
/// ```
/// use willow25::prelude::*;
///
/// let namespace_id = NamespaceId::from([17; NAMESPACE_ID_WIDTH]);
/// assert_eq!(namespace_id.as_bytes(), &[17;32]);
/// ```
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(feature = "dev", derive(Arbitrary))]
pub struct NamespaceId([u8; NAMESPACE_ID_WIDTH]);

impl fmt::Debug for NamespaceId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_tuple("NamespaceId")
            .field(&NamespaceIdHexFormatter(self.0))
            .finish()
    }
}

impl From<[u8; NAMESPACE_ID_WIDTH]> for NamespaceId {
    fn from(value: [u8; NAMESPACE_ID_WIDTH]) -> Self {
        Self(value)
    }
}

impl NamespaceId {
    /// Returns the raw bytes that make up this namespace id.
    ///
    /// This type deliberately does not provide implementations of [`AsRef`], [`Deref`](core::ops::Deref) or [`Borrow`](core::borrow::Borrow), to make it more difficult to leak information accidentally. Apologies if this is inconvenient.
    pub fn as_bytes(&self) -> &[u8; NAMESPACE_ID_WIDTH] {
        &self.0
    }
}

/// The type of [SubspaceIds](https://willowprotocol.org/specs/data-model/index.html#SubspaceId) used by [Willow’25](https://macromania--macromania.deno.dev/specs/willow25/index.html#willow25_data_model).
///
/// This is a thin wrapper around `[u8; SUBSPACE_ID_WIDTH]`.
///
/// ```
/// use willow25::prelude::*;
///
/// let subspace_id = SubspaceId::from([17; SUBSPACE_ID_WIDTH]);
/// assert_eq!(subspace_id.as_bytes(), &[17;32]);
/// ```
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(feature = "dev", derive(Arbitrary))]
pub struct SubspaceId([u8; SUBSPACE_ID_WIDTH]);

impl fmt::Debug for SubspaceId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_tuple("SubspaceId")
            .field(&HexFormatter(self.0))
            .finish()
    }
}

impl From<[u8; SUBSPACE_ID_WIDTH]> for SubspaceId {
    fn from(value: [u8; SUBSPACE_ID_WIDTH]) -> Self {
        Self(value)
    }
}

impl SubspaceId {
    /// Returns the raw bytes that make up this subspace id.
    ///
    /// This type deliberately does not provide implementations of [`AsRef`], [`Deref`](core::ops::Deref) or [`Borrow`](core::borrow::Borrow), to make it more difficult to leak information accidentally. Apologies if this is inconvenient.
    pub fn as_bytes(&self) -> &[u8; SUBSPACE_ID_WIDTH] {
        &self.0
    }
}

/// The type of [PayloadDigests](https://willowprotocol.org/specs/data-model/index.html#PayloadDigest) used by [Willow’25](https://macromania--macromania.deno.dev/specs/willow25/index.html#willow25_data_model).
///
/// This is a thin wrapper around [`William3Digest`].
#[derive(Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(feature = "dev", derive(Arbitrary))]
pub struct PayloadDigest(William3Digest);

impl fmt::Debug for PayloadDigest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_tuple("PayloadDigest")
            .field(&HexFormatter(self.0.clone().into_bytes()))
            .finish()
    }
}

impl From<[u8; PAYLOAD_DIGEST_WIDTH]> for PayloadDigest {
    fn from(value: [u8; PAYLOAD_DIGEST_WIDTH]) -> Self {
        Self(value.into())
    }
}

impl From<William3Digest> for PayloadDigest {
    fn from(value: William3Digest) -> Self {
        Self(value)
    }
}

impl AsRef<William3Digest> for PayloadDigest {
    fn as_ref(&self) -> &William3Digest {
        &self.0
    }
}

impl AsMut<William3Digest> for PayloadDigest {
    fn as_mut(&mut self) -> &mut William3Digest {
        &mut self.0
    }
}

impl From<PayloadDigest> for William3Digest {
    fn from(value: PayloadDigest) -> Self {
        value.0
    }
}

impl PayloadDigest {
    /// Hashes a bytestring into the corrsponding [`PayloadDigest`].
    ///
    /// ```
    /// use willow25::prelude::*;
    ///
    /// assert_eq!(
    ///     PayloadDigest::from_payload(b"See all the sights!"),
    ///     [
    ///         30, 72, 189, 217, 105, 47, 66, 151,
    ///         107, 162, 70, 193, 110, 66, 169, 91,
    ///         102, 134, 136, 3, 177, 198, 63, 147,
    ///         147, 222, 117, 245, 149, 243, 155, 150,
    ///     ].into(),
    /// );
    /// ```
    pub fn from_payload<Payload: AsRef<[u8]>>(payload: Payload) -> Self {
        let mut hasher = William3Hasher::new();
        hasher.write(payload.as_ref());

        hasher.finish().into()
    }

    /// Converts `self` into the underlying byte array.
    ///
    /// This type deliberately does not provide this functionality through a trait, in order to make it less likely to leak values secrets.
    pub fn into_bytes(self) -> [u8; PAYLOAD_DIGEST_WIDTH] {
        self.0.into_bytes()
    }

    /// Returns a reference to the underlying byte array.
    ///
    /// This type deliberately does not provide this functionality through a trait, in order to make it less likely to leak values secrets.
    pub fn as_bytes(&self) -> &[u8; PAYLOAD_DIGEST_WIDTH] {
        self.0.as_bytes()
    }

    /// Returns a mutable reference to the underlying byte array.
    ///
    /// This type deliberately does not provide this functionality through a trait, in order to make it less likely to leak values secrets.
    pub fn as_mut_bytes(&mut self) -> &mut [u8; PAYLOAD_DIGEST_WIDTH] {
        self.0.as_mut_bytes()
    }
}

struct HexFormatter<const N: usize>([u8; N]);

impl<const N: usize> fmt::Debug for HexFormatter<N> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut buffer = const_hex::Buffer::<N>::new();
        let printed = buffer.format(&self.0);
        f.write_str(printed)
    }
}

struct NamespaceIdHexFormatter<const N: usize>([u8; N]);

impl<const N: usize> fmt::Debug for NamespaceIdHexFormatter<N> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // First render a `+` if the namespace is communal, and a `-` if it is not.
        if self.0[31] & 0b0000_0001 == 0 {
            f.write_str("+")?;
        } else {
            f.write_str("-")?;
        }

        // Then render the bytes as lowercase hex.
        let mut buffer = const_hex::Buffer::<N>::new();
        let printed = buffer.format(&self.0);
        f.write_str(printed)
    }
}
