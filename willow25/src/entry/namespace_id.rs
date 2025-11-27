use core::fmt;

#[cfg(feature = "dev")]
use arbitrary::Arbitrary;

use ufotofu::codec_prelude::*;

use order_theory::{
    GreatestElement, LeastElement, LowerSemilattice, PredecessorExceptForLeast,
    SuccessorExceptForGreatest, TryPredecessor, TrySuccessor, UpperSemilattice,
};

/// The width of a [`NamespaceId`] in bytes: 32.
///
/// [Specification](https://macromania--macromania.deno.dev/specs/willow25/index.html#willow25_data_model)
pub const NAMESPACE_ID_WIDTH: usize = 32;

wrapper! {
    /// The type of [NamespaceIds](https://willowprotocol.org/specs/data-model/index.html#NamespaceId) used by [Willow’25](https://macromania--macromania.deno.dev/specs/willow25/index.html#willow25_data_model).
    ///
    /// This is a thin wrapper around `[u8; NAMESPACE_ID_WIDTH]`.
    ///
    /// ```
    /// use willow25::prelude::*;
    ///
    /// let namespace_id = NamespaceId::from([17; NAMESPACE_ID_WIDTH]);
    /// assert_eq!(namespace_id.as_bytes(), &[17; 32]);
    /// ```
    #[derive(Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
    #[cfg_attr(feature = "dev", derive(Arbitrary))]
    NamespaceId; [u8; NAMESPACE_ID_WIDTH]
}

impl fmt::Debug for NamespaceId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_tuple("NamespaceId")
            .field(&NamespaceIdHexFormatter(self.0))
            .finish()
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

impl LeastElement for NamespaceId {
    fn least() -> Self {
        <[u8; NAMESPACE_ID_WIDTH]>::least().into()
    }
}

impl GreatestElement for NamespaceId {
    fn greatest() -> Self {
        <[u8; NAMESPACE_ID_WIDTH]>::greatest().into()
    }
}

impl LowerSemilattice for NamespaceId {
    fn greatest_lower_bound(&self, other: &Self) -> Self {
        self.0.greatest_lower_bound(other.as_bytes()).into()
    }
}

impl UpperSemilattice for NamespaceId {
    fn least_upper_bound(&self, other: &Self) -> Self {
        self.0.least_upper_bound(other.as_bytes()).into()
    }
}

impl TryPredecessor for NamespaceId {
    fn try_predecessor(&self) -> Option<Self> {
        self.0.try_predecessor().map(Self)
    }
}

impl TrySuccessor for NamespaceId {
    fn try_successor(&self) -> Option<Self> {
        self.0.try_successor().map(Self)
    }
}

impl PredecessorExceptForLeast for NamespaceId {}

impl SuccessorExceptForGreatest for NamespaceId {}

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

impl Encodable for NamespaceId {
    async fn encode<C>(&self, consumer: &mut C) -> Result<(), C::Error>
    where
        C: BulkConsumer<Item = u8> + ?Sized,
    {
        consumer
            .consume_full_slice(&self.0)
            .await
            .map_err(|err| err.into_reason())
    }
}

impl EncodableKnownLength for NamespaceId {
    fn len_of_encoding(&self) -> usize {
        NAMESPACE_ID_WIDTH
    }
}

impl Decodable for NamespaceId {
    type ErrorReason = Infallible;

    async fn decode<P>(
        producer: &mut P,
    ) -> Result<Self, DecodeError<P::Final, P::Error, Self::ErrorReason>>
    where
        P: BulkProducer<Item = u8> + ?Sized,
        Self: Sized,
    {
        let mut buf = [0; NAMESPACE_ID_WIDTH];
        producer.overwrite_full_slice(&mut buf).await?;
        Ok(Self(buf))
    }
}

impl DecodableCanonic for NamespaceId {
    type ErrorCanonic = Infallible;

    async fn decode_canonic<P>(
        producer: &mut P,
    ) -> Result<Self, DecodeError<P::Final, P::Error, Self::ErrorCanonic>>
    where
        P: BulkProducer<Item = u8> + ?Sized,
        Self: Sized,
    {
        Self::decode(producer).await
    }
}
