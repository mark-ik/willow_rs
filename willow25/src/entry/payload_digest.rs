use core::fmt;

use anyhash::{Hasher, HasherWrite};

#[cfg(feature = "dev")]
use arbitrary::Arbitrary;

use bab_rs::{William3Digest, William3Hasher};
use order_theory::{
    GreatestElement, LeastElement, LowerSemilattice, PredecessorExceptForLeast,
    SuccessorExceptForGreatest, TryPredecessor, TrySuccessor, UpperSemilattice,
};

use super::HexFormatter;

/// The width of a [`PayloadDigest`] in bytes: 32.
///
/// [Specification](https://macromania--macromania.deno.dev/specs/willow25/index.html#willow25_data_model)
pub const PAYLOAD_DIGEST_WIDTH: usize = bab_rs::WIDTH;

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

impl LeastElement for PayloadDigest {
    fn least() -> Self {
        William3Digest::least().into()
    }
}

impl GreatestElement for PayloadDigest {
    fn greatest() -> Self {
        William3Digest::greatest().into()
    }
}

impl LowerSemilattice for PayloadDigest {
    fn greatest_lower_bound(&self, other: &Self) -> Self {
        self.0.greatest_lower_bound(other.as_ref()).into()
    }
}

impl UpperSemilattice for PayloadDigest {
    fn least_upper_bound(&self, other: &Self) -> Self {
        self.0.least_upper_bound(other.as_ref()).into()
    }
}

impl TryPredecessor for PayloadDigest {
    fn try_predecessor(&self) -> Option<Self> {
        self.0.try_predecessor().map(Self)
    }
}

impl TrySuccessor for PayloadDigest {
    fn try_successor(&self) -> Option<Self> {
        self.0.try_successor().map(Self)
    }
}

impl PredecessorExceptForLeast for PayloadDigest {}

impl SuccessorExceptForGreatest for PayloadDigest {}
