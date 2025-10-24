use core::fmt;

#[cfg(feature = "dev")]
use arbitrary::Arbitrary;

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
pub const PAYLOAD_DIGEST_WIDTH: usize = 32;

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
/// This is a thin wrapper around `[u8; PAYLOAD_DIGEST_WIDTH]`.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(feature = "dev", derive(Arbitrary))]
pub struct PayloadDigest([u8; PAYLOAD_DIGEST_WIDTH]);

impl fmt::Debug for PayloadDigest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_tuple("PayloadDigest")
            .field(&HexFormatter(self.0))
            .finish()
    }
}

impl From<[u8; PAYLOAD_DIGEST_WIDTH]> for PayloadDigest {
    fn from(value: [u8; PAYLOAD_DIGEST_WIDTH]) -> Self {
        Self(value)
    }
}

impl PayloadDigest {
    /// Returns the raw bytes that make up this payload digest.
    ///
    /// This type deliberately does not provide implementations of [`AsRef`], [`Deref`](core::ops::Deref) or [`Borrow`](core::borrow::Borrow), to make it more difficult to leak information accidentally. Apologies if this is inconvenient.
    ///
    /// ```
    /// use willow25::prelude::*;
    ///
    /// let namespace_id = PayloadDigest::from([17; PAYLOAD_DIGEST_WIDTH]);
    /// assert_eq!(namespace_id.as_bytes(), &[17;32]);
    /// ```
    pub fn as_bytes(&self) -> &[u8; PAYLOAD_DIGEST_WIDTH] {
        &self.0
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

/// Returns the timestamp for the current moment, expressed as microseconds in [International Atomic Time (TAI)](https://en.wikipedia.org/wiki/International_Atomic_Time) since the J1900 reference epoch (1900-01-01 at noon).
pub fn current_timestamp() -> Timestamp {
    todo!();
    // hifitime::Epoch::now()
    //     // .unwrap()
    //     .to_tai_duration()
    //     .total_nanoseconds()
    //     / 1000
}

// #[test]
// fn foo() {
//     assert!(
//         false,
//         "{:?}",
//         hifitime::Epoch::now()
//             .unwrap()
//             .to_tai_duration()
//             .total_nanoseconds()
//             / 1000
//     );
// }
