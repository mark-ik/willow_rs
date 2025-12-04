#[cfg(feature = "dev")]
use arbitrary::Arbitrary;

use ed25519_dalek::Signature;

wrapper! {
    /// A secure digital signature, issued by a [`NamespaceSecret`](crate::prelude::NamespaceSecret) and verifiable with the corresponding [`NamespaceId`](crate::prelude::NamespaceId).
    ///
    /// This type is a fairly thin wrapper around [`ed25519_dalek::Signature`], use the [`From`] implementations to convert between the two.
    ///
    /// Chances are you never need to interact with this type directly, the [`meadowcap`] module should handle all authentication needs for you.
    #[derive(PartialEq, Eq, Clone)]
    NamespaceSignature; Signature
}

#[cfg(feature = "dev")]
impl<'a> Arbitrary<'a> for NamespaceSignature {
    fn arbitrary(u: &mut arbitrary::Unstructured<'a>) -> arbitrary::Result<Self> {
        Ok(Self(Signature::from_bytes(&Arbitrary::arbitrary(u)?)))
    }
}
