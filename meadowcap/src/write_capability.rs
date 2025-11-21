#[cfg(feature = "dev")]
use arbitrary::Arbitrary;

use crate::raw::PossiblyValidWriteCapability;

/// A write capability [valid](https://willowprotocol.org/specs/meadowcap/index.html#cap_valid) write capability.
///
/// [TODO example]
///
/// [TODO impl codec]
///
/// [TODO impl From for PossiblyValid one]
#[derive(Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub struct WriteCapability<
    const MCL: usize,
    const MCC: usize,
    const MPL: usize,
    NamespacePublicKey,
    NamespaceSignature,
    UserPublicKey,
    UserSignature,
> {
    pub(crate) inner: PossiblyValidWriteCapability<
        MCL,
        MCC,
        MPL,
        NamespacePublicKey,
        NamespaceSignature,
        UserPublicKey,
        UserSignature,
    >,
}
