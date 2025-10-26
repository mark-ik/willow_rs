use core::fmt;

#[cfg(feature = "dev")]
use arbitrary::Arbitrary;

use order_theory::{
    GreatestElement, LeastElement, LowerSemilattice, PredecessorExceptForLeast,
    SuccessorExceptForGreatest, TryPredecessor, TrySuccessor, UpperSemilattice,
};

use super::HexFormatter;

/// The width of a [`SubspaceId`] in bytes: 32.
///
/// [Specification](https://macromania--macromania.deno.dev/specs/willow25/index.html#willow25_data_model)
pub const SUBSPACE_ID_WIDTH: usize = 32;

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
#[derive(Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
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

impl LeastElement for SubspaceId {
    fn least() -> Self {
        <[u8; SUBSPACE_ID_WIDTH]>::least().into()
    }
}

impl GreatestElement for SubspaceId {
    fn greatest() -> Self {
        <[u8; SUBSPACE_ID_WIDTH]>::greatest().into()
    }
}

impl LowerSemilattice for SubspaceId {
    fn greatest_lower_bound(&self, other: &Self) -> Self {
        self.0.greatest_lower_bound(other.as_bytes()).into()
    }
}

impl UpperSemilattice for SubspaceId {
    fn least_upper_bound(&self, other: &Self) -> Self {
        self.0.least_upper_bound(other.as_bytes()).into()
    }
}

impl TryPredecessor for SubspaceId {
    fn try_predecessor(&self) -> Option<Self> {
        self.0.try_predecessor().map(Self)
    }
}

impl TrySuccessor for SubspaceId {
    fn try_successor(&self) -> Option<Self> {
        self.0.try_successor().map(Self)
    }
}

impl PredecessorExceptForLeast for SubspaceId {}

impl SuccessorExceptForGreatest for SubspaceId {}
