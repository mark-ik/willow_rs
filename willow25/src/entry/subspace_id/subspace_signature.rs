#[cfg(feature = "dev")]
use arbitrary::Arbitrary;

use ed25519_dalek::Signature;

wrapper! {
    /// A secure digital signature, issued by a [`SubspaceSecret`](crate::prelude::SubspaceSecret) and verifiable with the corresponding [`SubspaceId`](crate::prelude::SubspaceId).
    ///
    /// This type is a fairly thin wrapper around [`ed25519_dalek::Signature`], use the [`From`] implementations to convert between the two.
    ///
    /// Chances are you never need to interact with this type directly, the [`meadowcap`] module should handle all authentication needs for you.
    #[derive(PartialEq, Eq, Clone)]
    SubspaceSignature; Signature
}

#[cfg(feature = "dev")]
impl<'a> Arbitrary<'a> for SubspaceSignature {
    fn arbitrary(u: &mut arbitrary::Unstructured<'a>) -> arbitrary::Result<Self> {
        Ok(Self(Signature::from_bytes(&Arbitrary::arbitrary(u)?)))
    }
}
