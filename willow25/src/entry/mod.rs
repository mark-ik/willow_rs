#[cfg(feature = "dev")]
use arbitrary::Arbitrary;

pub use willow_data_model::entry::Timestamp;

mod keylike;
pub use keylike::*;

mod entry;
pub use entry::*;

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug, Hash)]
#[cfg_attr(feature = "dev", derive(Arbitrary))]
pub struct NamespaceId([u8; 32]);

impl From<[u8; 32]> for NamespaceId {
    fn from(value: [u8; 32]) -> Self {
        Self(value)
    }
}

impl NamespaceId {
    /// Returns the raw bytes that make up this namespace id.
    ///
    /// This type deliberately does not provide implementations of [`AsRef`], [`Deref`](core::ops::Deref) or [`Borrow`](core::borrow::Borrow), to make it more difficult to leak information accidentally. Apologies if this is inconvenient.
    pub fn as_bytes(&self) -> &[u8; 32] {
        &self.0
    }
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug, Hash)]
#[cfg_attr(feature = "dev", derive(Arbitrary))]
pub struct SubspaceId([u8; 32]);

impl From<[u8; 32]> for SubspaceId {
    fn from(value: [u8; 32]) -> Self {
        Self(value)
    }
}

impl SubspaceId {
    /// Returns the raw bytes that make up this subspace id.
    ///
    /// This type deliberately does not provide implementations of [`AsRef`], [`Deref`](core::ops::Deref) or [`Borrow`](core::borrow::Borrow), to make it more difficult to leak information accidentally. Apologies if this is inconvenient.
    pub fn as_bytes(&self) -> &[u8; 32] {
        &self.0
    }
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug, Hash)]
#[cfg_attr(feature = "dev", derive(Arbitrary))]
pub struct PayloadDigest([u8; 32]);

impl From<[u8; 32]> for PayloadDigest {
    fn from(value: [u8; 32]) -> Self {
        Self(value)
    }
}

impl PayloadDigest {
    /// Returns the raw bytes that make up this payload digest.
    ///
    /// This type deliberately does not provide implementations of [`AsRef`], [`Deref`](core::ops::Deref) or [`Borrow`](core::borrow::Borrow), to make it more difficult to leak information accidentally. Apologies if this is inconvenient.
    pub fn as_bytes(&self) -> &[u8; 32] {
        &self.0
    }
}

// impl anyhash::BuildHasher<PayloadDigest> for () {
//     type Hasher = !;

//     fn build_hasher(&self) -> Self::Hasher {
//         todo!()
//     }
// }
