#[cfg(feature = "dev")]
use arbitrary::Arbitrary;

use order_theory::{PredecessorExceptForLeast, SuccessorExceptForGreatest};
use ufotofu::codec_prelude::*;
use willow_data_model::prelude::*;

use crate::{
    WriteCapability,
    raw::{AccessMode, Delegation, Genesis},
};

use super::RawCapability;

/// A write capability that has not been checked for [validity](https://willowprotocol.org/specs/meadowcap/index.html#cap_valid).
///
/// This is a low-level type. If possible, you should prefer using [`WriteCapability`](crate::WriteCapability).
///
/// [TODO example]
#[derive(Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
#[cfg_attr(feature = "dev", derive(Arbitrary))]
pub struct PossiblyValidWriteCapability<
    const MCL: usize,
    const MCC: usize,
    const MPL: usize,
    NamespacePublicKey,
    NamespaceSignature,
    UserPublicKey,
    UserSignature,
> {
    inner: RawCapability<
        MCL,
        MCC,
        MPL,
        NamespacePublicKey,
        NamespaceSignature,
        UserPublicKey,
        UserSignature,
    >,
}

impl<
    const MCL: usize,
    const MCC: usize,
    const MPL: usize,
    NamespacePublicKey,
    NamespaceSignature,
    UserPublicKey,
    UserSignature,
>
    PossiblyValidWriteCapability<
        MCL,
        MCC,
        MPL,
        NamespacePublicKey,
        NamespaceSignature,
        UserPublicKey,
        UserSignature,
    >
{
    /// Returns the [receiver](https://willowprotocol.org/specs/meadowcap/index.html#cap_receiver) of this capability (assuming it is valid).
    ///
    /// [TODO example]
    pub fn receiver(&self) -> &UserPublicKey {
        self.inner.receiver()
    }

    /// Returns the [namespace id to which this grants access](https://willowprotocol.org/specs/meadowcap/index.html#cap_granted_namespace) (assuming this capability is valid).
    ///
    /// [TODO example]
    pub fn granted_namespace(&self) -> &NamespacePublicKey {
        self.inner.granted_namespace()
    }

    /// Returns a reference to the [area to which this grants access](https://willowprotocol.org/specs/meadowcap/index.html#cap_granted_area) (assuming this capability is valid), or `None` if there is no delegation step which restricts the initial area.
    ///
    /// This method is slightly inconvenient to work with (you need special logic if there are no delegation steps), but it is efficient because it never explicitly creates a new area value. For the more convenient version, see [`granted_area`](PossiblyValidWriteCapability::granted_area).
    ///
    /// [TODO example]
    pub fn granted_area_ref(&self) -> Option<&Area<MCL, MCC, MPL, UserPublicKey>> {
        self.inner.granted_area_ref()
    }

    /// Returns the [`Genesis`] of this capability.
    ///
    /// [TODO example]
    pub fn genesis(&self) -> &Genesis<NamespacePublicKey, UserPublicKey, NamespaceSignature> {
        self.inner.genesis()
    }

    /// Returns `true` if and only if this is an owned capability.
    ///
    /// [TODO example]
    pub fn is_owned(&self) -> bool {
        self.inner.is_owned()
    }

    /// Returns a slice of the [`Delegations`](Delegation) of this capability.
    ///
    /// [TODO example]
    pub fn delegations(&self) -> &[Delegation<MCL, MCC, MPL, UserPublicKey, UserSignature>] {
        self.inner.delegations()
    }

    /// Creates a new [communal](https://willowprotocol.org/specs/meadowcap/index.html#communal_capabilities) write capability with no delegations.
    ///
    /// [TODO example]
    pub fn new_communal(namespace_key: NamespacePublicKey, user_key: UserPublicKey) -> Self {
        Self {
            inner: RawCapability::new_communal(super::AccessMode::Write, namespace_key, user_key),
        }
    }

    /// Creates a new [owned](https://willowprotocol.org/specs/meadowcap/index.html#owned_capabilities) write capability with no delegations.
    ///
    /// [TODO example]
    pub fn new_owned(
        namespace_key: NamespacePublicKey,
        user_key: UserPublicKey,
        initial_authorisation: NamespaceSignature,
    ) -> Self {
        Self {
            inner: RawCapability::new_owned(
                super::AccessMode::Write,
                namespace_key,
                user_key,
                initial_authorisation,
            ),
        }
    }

    /// Appends a new [`Delegation`] to this capability, without checking whether it is valid.
    ///
    /// [TODO example]
    pub fn append_delegation(
        &mut self,
        delegation: Delegation<MCL, MCC, MPL, UserPublicKey, UserSignature>,
    ) {
        self.inner.append_delegation(delegation)
    }

    /// Converts `self` into a [`WriteCapability`] **without enforcing [validity](https://willowprotocol.org/specs/meadowcap/index.html#cap_valid)**.
    ///
    /// See [`into_write_capability`](PossiblyValidWriteCapability::into_write_capability) for the safe (but less performant) version of this.
    ///
    /// [TODO example]
    ///
    /// #### Safety
    ///
    /// Undefined behaviour may occur if `self` is not [valid](https://willowprotocol.org/specs/meadowcap/index.html#cap_valid).
    pub unsafe fn into_write_capability_unchecked(
        self,
    ) -> WriteCapability<
        MCL,
        MCC,
        MPL,
        NamespacePublicKey,
        NamespaceSignature,
        UserPublicKey,
        UserSignature,
    > {
        WriteCapability { inner: self }
    }
}

impl<
    const MCL: usize,
    const MCC: usize,
    const MPL: usize,
    NamespacePublicKey,
    NamespaceSignature,
    UserPublicKey,
    UserSignature,
>
    PossiblyValidWriteCapability<
        MCL,
        MCC,
        MPL,
        NamespacePublicKey,
        NamespaceSignature,
        UserPublicKey,
        UserSignature,
    >
where
    UserPublicKey: Clone + Ord + PredecessorExceptForLeast + SuccessorExceptForGreatest,
{
    /// Returns by value the [area to which this grants access](https://willowprotocol.org/specs/meadowcap/index.html#cap_granted_area) (assuming this capability is valid).
    ///
    /// Prefer using [`includes`](PossiblyValidWriteCapability::includes), [`includes_area`](PossiblyValidWriteCapability::includes_area) or [`granted_area_ref`](PossiblyValidWriteCapability::granted_area_ref) whenever applicable, as these are more efficient.
    ///
    /// [TODO example]
    pub fn granted_area(&self) -> Area<MCL, MCC, MPL, UserPublicKey> {
        self.inner.granted_area()
    }

    /// Returns whether the given area is contained in the [granted area](PossiblyValidWriteCapability::granted_area_ref) of this capability.
    ///
    /// [TODO example]
    pub fn includes_area(&self, area: &Area<MCL, MCC, MPL, UserPublicKey>) -> bool {
        self.inner.includes_area(area)
    }
}

impl<
    const MCL: usize,
    const MCC: usize,
    const MPL: usize,
    NamespacePublicKey,
    NamespaceSignature,
    UserPublicKey,
    UserSignature,
>
    PossiblyValidWriteCapability<
        MCL,
        MCC,
        MPL,
        NamespacePublicKey,
        NamespaceSignature,
        UserPublicKey,
        UserSignature,
    >
where
    UserPublicKey: Clone + Ord + PredecessorExceptForLeast + SuccessorExceptForGreatest,
    NamespacePublicKey: PartialEq,
{
    /// Returns whether the given [namespaced](Namespaced) [coordinate](Coordinatelike) is covered by this capability.
    ///
    /// [TODO example]
    pub fn includes<T>(&self, t: &T) -> bool
    where
        T: Namespaced<NamespacePublicKey> + Coordinatelike<MCL, MCC, MPL, UserPublicKey>,
    {
        self.inner.includes(t)
    }
}

impl<
    const MCL: usize,
    const MCC: usize,
    const MPL: usize,
    NamespacePublicKey,
    NamespaceSignature,
    UserPublicKey,
    UserSignature,
>
    PossiblyValidWriteCapability<
        MCL,
        MCC,
        MPL,
        NamespacePublicKey,
        NamespaceSignature,
        UserPublicKey,
        UserSignature,
    >
{
    /// Returns whether this capability is [valid](https://willowprotocol.org/specs/meadowcap/index.html#cap_valid).
    pub fn is_valid(&self) -> bool {
        self.inner.is_valid()
    }

    /// Converts `self` into a [`WriteCapability`], or returning `Err(self)` if `self` is not [valid](https://willowprotocol.org/specs/meadowcap/index.html#cap_valid).
    ///
    /// See [`into_write_capability_unchecked`](PossiblyValidWriteCapability::into_write_capability_unchecked) for the unsafesafe (but more efficient) version of this.
    ///
    /// [TODO example]
    pub fn into_write_capability(
        self,
    ) -> Result<
        WriteCapability<
            MCL,
            MCC,
            MPL,
            NamespacePublicKey,
            NamespaceSignature,
            UserPublicKey,
            UserSignature,
        >,
        Self,
    > {
        if self.is_valid() {
            Ok(
                // SAFETY: this is safe if `self.is_valid()` is true, and we only enter this branch if it is.
                unsafe { self.into_write_capability_unchecked() },
            )
        } else {
            Err(self)
        }
    }
}

/// Implements encoding according to the [encode_mc_capability](https://willowprotocol.org/specs/encodings/index.html#encode_mc_capability) encoding function.
impl<
    const MCL: usize,
    const MCC: usize,
    const MPL: usize,
    NamespacePublicKey,
    NamespaceSignature,
    UserPublicKey,
    UserSignature,
> Encodable
    for PossiblyValidWriteCapability<
        MCL,
        MCC,
        MPL,
        NamespacePublicKey,
        NamespaceSignature,
        UserPublicKey,
        UserSignature,
    >
{
    async fn encode<C>(&self, consumer: &mut C) -> Result<(), C::Error>
    where
        C: BulkConsumer<Item = u8> + ?Sized,
    {
        self.inner.encode(consumer).await
    }
}

impl<
    const MCL: usize,
    const MCC: usize,
    const MPL: usize,
    NamespacePublicKey,
    NamespaceSignature,
    UserPublicKey,
    UserSignature,
> EncodableKnownLength
    for PossiblyValidWriteCapability<
        MCL,
        MCC,
        MPL,
        NamespacePublicKey,
        NamespaceSignature,
        UserPublicKey,
        UserSignature,
    >
{
    fn len_of_encoding(&self) -> usize {
        self.inner.len_of_encoding()
    }
}

/// Implements decoding according to the [EncodeMcCapability](https://willowprotocol.org/specs/encodings/index.html#EncodeMcCapability) encoding relation, and further errors if the decoded capability is a read capability. **Does not check the validity** of the decoded capability.
impl<
    const MCL: usize,
    const MCC: usize,
    const MPL: usize,
    NamespacePublicKey,
    NamespaceSignature,
    UserPublicKey,
    UserSignature,
> Decodable
    for PossiblyValidWriteCapability<
        MCL,
        MCC,
        MPL,
        NamespacePublicKey,
        NamespaceSignature,
        UserPublicKey,
        UserSignature,
    >
{
    type ErrorReason = Blame;

    async fn decode<P>(
        producer: &mut P,
    ) -> Result<Self, DecodeError<P::Final, P::Error, Self::ErrorReason>>
    where
        P: BulkProducer<Item = u8> + ?Sized,
        Self: Sized,
    {
        let decoded: RawCapability<
            MCL,
            MCC,
            MPL,
            NamespacePublicKey,
            NamespaceSignature,
            UserPublicKey,
            UserSignature,
        > = producer.produce_decoded().await?;

        if decoded.access_mode() == AccessMode::Write {
            return Ok(Self { inner: decoded });
        } else {
            Err(DecodeError::Other(Blame::TheirFault))
        }
    }
}

/// Implements decoding according to the [encode_mc_capability](https://willowprotocol.org/specs/encodings/index.html#encode_mc_capability) encoding function, and further errors if the decoded capability is a read capability. **Does not check the validity** of the decoded capability.
impl<
    const MCL: usize,
    const MCC: usize,
    const MPL: usize,
    NamespacePublicKey,
    NamespaceSignature,
    UserPublicKey,
    UserSignature,
> DecodableCanonic
    for PossiblyValidWriteCapability<
        MCL,
        MCC,
        MPL,
        NamespacePublicKey,
        NamespaceSignature,
        UserPublicKey,
        UserSignature,
    >
{
    type ErrorCanonic = Blame;

    async fn decode_canonic<P>(
        producer: &mut P,
    ) -> Result<Self, DecodeError<P::Final, P::Error, Self::ErrorCanonic>>
    where
        P: BulkProducer<Item = u8> + ?Sized,
        Self: Sized,
    {
        let decoded: RawCapability<
            MCL,
            MCC,
            MPL,
            NamespacePublicKey,
            NamespaceSignature,
            UserPublicKey,
            UserSignature,
        > = producer.produce_decoded_canonic().await?;

        if decoded.access_mode() == AccessMode::Write {
            return Ok(Self { inner: decoded });
        } else {
            Err(DecodeError::Other(Blame::TheirFault))
        }
    }
}
