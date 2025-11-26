#[cfg(feature = "dev")]
use arbitrary::Arbitrary;

use signature::Verifier;

use ufotofu::codec_prelude::*;

use willow_data_model::prelude::*;

use crate::raw::{Delegation, Genesis, InvalidCapability, PossiblyValidWriteCapability};

/// A write capability [valid](https://willowprotocol.org/specs/meadowcap/index.html#cap_valid) write capability.
///
/// [TODO] example
///
/// [TODO] impl codec
///
/// [TODO] impl Arbitrary
#[derive(Clone, PartialEq, Eq, Hash, Debug)]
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

impl<
    const MCL: usize,
    const MCC: usize,
    const MPL: usize,
    NamespacePublicKey,
    NamespaceSignature,
    UserPublicKey,
    UserSignature,
>
    WriteCapability<
        MCL,
        MCC,
        MPL,
        NamespacePublicKey,
        NamespaceSignature,
        UserPublicKey,
        UserSignature,
    >
{
    /// Returns the [receiver](https://willowprotocol.org/specs/meadowcap/index.html#cap_receiver) of this capability.
    ///
    /// ```
    /// # #[cfg(feature = "dev")]
    /// use willow_data_model::{prelude::*, test_parameters::*};
    /// use meadowcap::raw::*;
    ///
    /// # #[cfg(feature = "dev")] {
    /// let cap = WriteCapability::<
    ///     4, 4, 4,
    ///     TestNamespace,
    ///     TestNamespaceSignature,
    ///     TestSubspace,
    ///     TestSubspaceSignature,
    /// >::new_communal(Family, Alfie);
    ///
    /// assert_eq!(cap.receiver(), &Alfie);
    /// # }
    /// ```
    pub fn receiver(&self) -> &UserPublicKey {
        self.inner.receiver()
    }

    /// Returns the [namespace id to which this grants access](https://willowprotocol.org/specs/meadowcap/index.html#cap_granted_namespace).
    ///
    /// ```
    /// # #[cfg(feature = "dev")]
    /// use willow_data_model::{prelude::*, test_parameters::*};
    /// use meadowcap::raw::*;
    ///
    /// # #[cfg(feature = "dev")] {
    /// let cap = WriteCapability::<
    ///     4, 4, 4,
    ///     TestNamespace,
    ///     TestNamespaceSignature,
    ///     TestSubspace,
    ///     TestSubspaceSignature,
    /// >::new_communal(Family, Alfie);
    ///
    /// assert_eq!(cap.granted_namespace(), &Family);
    /// # }
    /// ```
    pub fn granted_namespace(&self) -> &NamespacePublicKey {
        self.inner.granted_namespace()
    }

    /// Returns a reference to the [area to which this grants access](https://willowprotocol.org/specs/meadowcap/index.html#cap_granted_area), or `None` if there is no delegation step which restricts the initial area.
    ///
    /// This method is slightly inconvenient to work with (you need special logic if there are no delegation steps), but it is efficient because it never explicitly creates a new area value. For the more convenient version, see [`granted_area`](WriteCapability::granted_area).
    ///
    /// ```
    /// # #[cfg(feature = "dev")]
    /// use willow_data_model::{prelude::*, test_parameters::*};
    /// use meadowcap::raw::*;
    ///
    /// # #[cfg(feature = "dev")] {
    /// let mut cap = WriteCapability::<
    ///     4, 4, 4,
    ///     TestNamespace,
    ///     TestNamespaceSignature,
    ///     TestSubspace,
    ///     TestSubspaceSignature,
    /// >::new_communal(Family, Alfie);
    ///
    /// assert_eq!(cap.granted_area_ref(), None);
    ///
    /// let delegation = Delegation {
    ///     area: Area::new_subspace_area(Alfie),
    ///     user: Betty,
    ///     signature: AlfieSignature,
    /// };
    ///
    /// cap.append_delegation(delegation.clone());
    ///
    /// assert_eq!(cap.granted_area_ref(), Some(&Area::new_subspace_area(Alfie)));
    /// # }
    /// ```
    pub fn granted_area_ref(&self) -> Option<&Area<MCL, MCC, MPL, UserPublicKey>> {
        self.inner.granted_area_ref()
    }

    /// Returns the [`Genesis`] of this capability.
    ///
    /// ```
    /// # #[cfg(feature = "dev")]
    /// use willow_data_model::{prelude::*, test_parameters::*};
    /// use meadowcap::raw::*;
    ///
    /// # #[cfg(feature = "dev")] {
    /// let cap = WriteCapability::<
    ///     4, 4, 4,
    ///     TestNamespace,
    ///     TestNamespaceSignature,
    ///     TestSubspace,
    ///     TestSubspaceSignature,
    /// >::new_communal(Family, Alfie);
    ///
    /// assert_eq!(
    ///     cap.genesis(),
    ///     &Genesis::Communal(CommunalGenesis {
    ///         access_mode: AccessMode::Write,
    ///         namespace_key: Family,
    ///         user_key: Alfie,
    ///     }),
    /// );
    /// # }
    /// ```
    pub fn genesis(&self) -> &Genesis<NamespacePublicKey, NamespaceSignature, UserPublicKey> {
        self.inner.genesis()
    }

    /// Returns `true` if and only if this is an owned capability.
    ///
    /// ```
    /// # #[cfg(feature = "dev")]
    /// use willow_data_model::{prelude::*, test_parameters::*};
    /// use meadowcap::raw::*;
    ///
    /// # #[cfg(feature = "dev")] {
    /// let owncap = WriteCapability::<
    ///     4, 4, 4,
    ///     TestNamespace,
    ///     TestNamespaceSignature,
    ///     TestSubspace,
    ///     TestSubspaceSignature,
    /// >::new_owned(Family, Alfie, FamilySignature);
    ///
    /// assert!(owncap.is_owned());
    ///
    /// let comcap = WriteCapability::<
    ///     4, 4, 4,
    ///     TestNamespace,
    ///     TestNamespaceSignature,
    ///     TestSubspace,
    ///     TestSubspaceSignature,
    /// >::new_communal(Family, Alfie);
    ///
    /// assert!(!comcap.is_owned());
    /// # }
    /// ```
    pub fn is_owned(&self) -> bool {
        self.inner.is_owned()
    }

    /// Returns the [`Delegations`](Delegation) of this capability as a slice.
    ///
    /// ```
    /// # #[cfg(feature = "dev")]
    /// use willow_data_model::{prelude::*, test_parameters::*};
    /// use meadowcap::raw::*;
    ///
    /// # #[cfg(feature = "dev")] {
    /// let mut cap = WriteCapability::<
    ///     4, 4, 4,
    ///     TestNamespace,
    ///     TestNamespaceSignature,
    ///     TestSubspace,
    ///     TestSubspaceSignature,
    /// >::new_communal(Family, Alfie);
    ///
    /// assert!(cap.delegations().is_empty());
    ///
    /// let delegation = Delegation {
    ///     area: Area::new_subspace_area(Alfie),
    ///     user: Betty,
    ///     signature: AlfieSignature,
    /// };
    ///
    /// cap.append_delegation(delegation.clone());
    ///
    /// assert_eq!(cap.delegations()[0], delegation);
    /// # }
    /// ```
    pub fn delegations(&self) -> &[Delegation<MCL, MCC, MPL, UserPublicKey, UserSignature>] {
        self.inner.delegations()
    }

    /// Creates a new [communal](https://willowprotocol.org/specs/meadowcap/index.html#communal_capabilities) write capability with no delegations.
    ///
    /// ```
    /// # #[cfg(feature = "dev")]
    /// use willow_data_model::{prelude::*, test_parameters::*};
    /// use meadowcap::raw::*;
    ///
    /// # #[cfg(feature = "dev")] {
    /// let cap = WriteCapability::<
    ///     4, 4, 4,
    ///     TestNamespace,
    ///     TestNamespaceSignature,
    ///     TestSubspace,
    ///     TestSubspaceSignature,
    /// >::new_communal(Family, Alfie);
    ///
    /// assert!(!cap.is_owned());
    /// assert_eq!(cap.receiver(), &Alfie);
    /// assert_eq!(cap.granted_namespace(), &Family);
    /// assert_eq!(cap.granted_area(), Area::new_subspace_area(Alfie));
    /// assert!(cap.delegations().is_empty());
    /// # }
    /// ```
    pub fn new_communal(namespace_key: NamespacePublicKey, user_key: UserPublicKey) -> Self {
        Self {
            inner: PossiblyValidWriteCapability::new_communal(namespace_key, user_key),
        }
    }

    /// Creates a new [owned](https://willowprotocol.org/specs/meadowcap/index.html#owned_capabilities) write capability with no delegations.
    ///
    /// ```
    /// # #[cfg(feature = "dev")]
    /// use willow_data_model::{prelude::*, test_parameters::*};
    /// use meadowcap::raw::*;
    ///
    /// # #[cfg(feature = "dev")] {
    /// let cap = WriteCapability::<
    ///     4, 4, 4,
    ///     TestNamespace,
    ///     TestNamespaceSignature,
    ///     TestSubspace,
    ///     TestSubspaceSignature,
    /// >::new_owned(Family, Alfie, FamilySignature);
    ///
    /// assert!(cap.is_owned());
    /// assert_eq!(cap.receiver(), &Alfie);
    /// assert_eq!(cap.granted_namespace(), &Family);
    /// assert_eq!(cap.granted_area(), Area::full());
    /// assert!(cap.delegations().is_empty());
    /// # }
    /// ```
    pub fn new_owned(
        namespace_key: NamespacePublicKey,
        user_key: UserPublicKey,
        initial_authorisation: NamespaceSignature,
    ) -> Self {
        Self {
            inner: PossiblyValidWriteCapability::new_owned(
                namespace_key,
                user_key,
                initial_authorisation,
            ),
        }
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
    WriteCapability<
        MCL,
        MCC,
        MPL,
        NamespacePublicKey,
        NamespaceSignature,
        UserPublicKey,
        UserSignature,
    >
where
    UserPublicKey: PartialEq,
{
    /// Returns whether the given area is contained in the [granted area](WriteCapability::granted_area_ref) of this capability.
    ///
    /// ```
    /// # #[cfg(feature = "dev")]
    /// use willow_data_model::{prelude::*, test_parameters::*};
    /// use meadowcap::raw::*;
    ///
    /// # #[cfg(feature = "dev")] {
    /// let mut cap = WriteCapability::<
    ///     4, 4, 4,
    ///     TestNamespace,
    ///     TestNamespaceSignature,
    ///     TestSubspace,
    ///     TestSubspaceSignature,
    /// >::new_communal(Family, Alfie);
    ///
    /// assert!(cap.includes_area(&Area::new_subspace_area(Alfie)));
    /// assert!(!cap.includes_area(&Area::full()));
    /// # }
    /// ```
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
    WriteCapability<
        MCL,
        MCC,
        MPL,
        NamespacePublicKey,
        NamespaceSignature,
        UserPublicKey,
        UserSignature,
    >
where
    UserPublicKey: PartialEq + Clone,
{
    /// Returns by value the [area to which this grants access](https://willowprotocol.org/specs/meadowcap/index.html#cap_granted_area).
    ///
    /// Prefer using [`includes`](WriteCapability::includes), [`includes_area`](WriteCapability::includes_area) or [`granted_area_ref`](WriteCapability::granted_area_ref) whenever applicable, as these are more efficient.
    ///
    /// ```
    /// # #[cfg(feature = "dev")]
    /// use willow_data_model::{prelude::*, test_parameters::*};
    /// use meadowcap::raw::*;
    ///
    /// # #[cfg(feature = "dev")] {
    /// let mut cap = WriteCapability::<
    ///     4, 4, 4,
    ///     TestNamespace,
    ///     TestNamespaceSignature,
    ///     TestSubspace,
    ///     TestSubspaceSignature,
    /// >::new_communal(Family, Alfie);
    ///
    /// assert_eq!(cap.granted_area(), Area::new_subspace_area(Alfie));
    ///
    /// let delegation = Delegation {
    ///     area: Area::new_subspace_area(Alfie),
    ///     user: Betty,
    ///     signature: AlfieSignature,
    /// };
    ///
    /// cap.append_delegation(delegation.clone());
    ///
    /// assert_eq!(cap.granted_area(), Area::new_subspace_area(Alfie));
    /// # }
    /// ```
    pub fn granted_area(&self) -> Area<MCL, MCC, MPL, UserPublicKey> {
        self.inner.granted_area()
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
    WriteCapability<
        MCL,
        MCC,
        MPL,
        NamespacePublicKey,
        NamespaceSignature,
        UserPublicKey,
        UserSignature,
    >
where
    UserPublicKey: PartialEq,
    NamespacePublicKey: PartialEq,
{
    /// Returns whether the given [namespaced](Namespaced) [coordinate](Coordinatelike) is covered by this capability.
    ///
    /// ```
    /// # #[cfg(feature = "dev")]
    /// use willow_data_model::{prelude::*, test_parameters::*};
    /// use meadowcap::raw::*;
    ///
    /// # #[cfg(feature = "dev")] {
    /// let alfies_entry = Entry::builder()
    ///     .namespace_id(Family)
    ///     .subspace_id(Alfie)
    ///     .path(Path::<4, 4, 4>::new())
    ///     .timestamp(12345)
    ///     .payload_digest(Spades)
    ///     .payload_length(2)
    ///     .build().unwrap();
    ///
    /// let bettys_entry = Entry::prefilled_builder(&alfies_entry)
    ///     .subspace_id(Betty)
    ///     .build().unwrap();
    ///
    /// let mut cap = WriteCapability::<
    ///     4, 4, 4,
    ///     TestNamespace,
    ///     TestNamespaceSignature,
    ///     TestSubspace,
    ///     TestSubspaceSignature,
    /// >::new_communal(Family, Alfie);
    ///
    /// assert!(cap.includes(&alfies_entry));
    /// assert!(!cap.includes(&bettys_entry));
    /// # }
    /// ```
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
    WriteCapability<
        MCL,
        MCC,
        MPL,
        NamespacePublicKey,
        NamespaceSignature,
        UserPublicKey,
        UserSignature,
    >
where
    NamespacePublicKey: Verifier<NamespaceSignature> + EncodableKnownLength,
    NamespaceSignature: EncodableKnownLength,
    UserPublicKey: Verifier<UserSignature> + EncodableKnownLength + PartialEq,
    UserSignature: EncodableKnownLength,
{
    /// Appends a new [`Delegation`] to this capability, returning an error if the resulting granted area would not be included in the previous granted area. **Does not verify any signatures.**
    ///
    /// ```
    /// # #[cfg(feature = "dev")]
    /// use willow_data_model::{prelude::*, test_parameters::*};
    /// use meadowcap::raw::*;
    ///
    /// # #[cfg(feature = "dev")] {
    /// let mut cap = WriteCapability::<
    ///     4, 4, 4,
    ///     TestNamespace,
    ///     TestNamespaceSignature,
    ///     TestSubspace,
    ///     TestSubspaceSignature,
    /// >::new_communal(Family, Alfie);
    ///
    /// let contained_delegation = Delegation {
    ///     area: Area::new_subspace_area(Alfie),
    ///     user: Betty,
    ///     signature: AlfieSignature,
    /// };
    ///
    /// assert!(cap.try_append_delegation(contained_delegation).is_ok());
    ///
    /// let invalid_delegation = Delegation {
    ///     area: Area::new_subspace_area(Alfie),
    ///     user: Betty,
    ///     signature: BettySignature, // Invalid signature, Alfie should have signed this.
    /// };
    ///
    /// assert!(cap.try_append_delegation(invalid_delegation).is_err());
    /// # }
    /// ```
    pub fn try_append_delegation(
        &mut self,
        delegation: Delegation<MCL, MCC, MPL, UserPublicKey, UserSignature>,
    ) -> Result<(), InvalidCapability> {
        self.inner
            .inner
            .try_append_delegation_checking_validity(delegation)
    }

    /// Appends a new [`Delegation`] to this capability, panicking if the resulting granted area would not be included in the previous granted area. **Does not verify any signatures.**
    ///
    /// ```
    /// # #[cfg(feature = "dev")]
    /// use willow_data_model::{prelude::*, test_parameters::*};
    /// use meadowcap::raw::*;
    ///
    /// # #[cfg(feature = "dev")] {
    /// let mut cap = WriteCapability::<
    ///     4, 4, 4,
    ///     TestNamespace,
    ///     TestNamespaceSignature,
    ///     TestSubspace,
    ///     TestSubspaceSignature,
    /// >::new_communal(Family, Alfie);
    ///
    /// let contained_delegation = Delegation {
    ///     area: Area::new_subspace_area(Alfie),
    ///     user: Betty,
    ///     signature: AlfieSignature,
    /// };
    ///
    /// // Does not panic.
    /// cap.append_delegation(contained_delegation);
    /// # }
    /// ```
    ///
    /// ```should_panic
    /// # #[cfg(feature = "dev")]
    /// use willow_data_model::{prelude::*, test_parameters::*};
    /// use meadowcap::raw::*;
    ///
    /// # #[cfg(feature = "dev")] {
    /// let mut cap = WriteCapability::<
    ///     4, 4, 4,
    ///     TestNamespace,
    ///     TestNamespaceSignature,
    ///     TestSubspace,
    ///     TestSubspaceSignature,
    /// >::new_communal(Family, Alfie);
    ///
    /// let invalid_delegation = Delegation {
    ///     area: Area::new_subspace_area(Alfie),
    ///     user: Betty,
    ///     signature: BettySignature, // Invalid signature, Alfie should have signed this.
    /// };
    ///
    /// // Panics.
    /// cap.append_delegation(invalid_delegation)
    /// # }
    /// ```
    pub fn append_delegation(
        &mut self,
        delegation: Delegation<MCL, MCC, MPL, UserPublicKey, UserSignature>,
    ) {
        self.try_append_delegation(delegation).unwrap()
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
    for WriteCapability<
        MCL,
        MCC,
        MPL,
        NamespacePublicKey,
        NamespaceSignature,
        UserPublicKey,
        UserSignature,
    >
where
    NamespacePublicKey: Encodable,
    NamespaceSignature: Encodable,
    UserPublicKey: Encodable + PartialEq + Clone,
    UserSignature: Encodable,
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
    for WriteCapability<
        MCL,
        MCC,
        MPL,
        NamespacePublicKey,
        NamespaceSignature,
        UserPublicKey,
        UserSignature,
    >
where
    NamespacePublicKey: EncodableKnownLength,
    NamespaceSignature: EncodableKnownLength,
    UserPublicKey: EncodableKnownLength + PartialEq + Clone,
    UserSignature: EncodableKnownLength,
{
    fn len_of_encoding(&self) -> usize {
        self.inner.len_of_encoding()
    }
}

/// Implements decoding according to the [EncodeMcCapability](https://willowprotocol.org/specs/encodings/index.html#EncodeMcCapability) encoding relation, and further errors if the decoded capability is a read capability.
impl<
    const MCL: usize,
    const MCC: usize,
    const MPL: usize,
    NamespacePublicKey,
    NamespaceSignature,
    UserPublicKey,
    UserSignature,
> Decodable
    for WriteCapability<
        MCL,
        MCC,
        MPL,
        NamespacePublicKey,
        NamespaceSignature,
        UserPublicKey,
        UserSignature,
    >
where
    NamespacePublicKey: Verifier<NamespaceSignature>
        + EncodableKnownLength
        + DecodableCanonic<ErrorCanonic = Blame>,
    NamespaceSignature: EncodableKnownLength + DecodableCanonic<ErrorCanonic = Blame>,
    UserPublicKey: Verifier<UserSignature>
        + EncodableKnownLength
        + DecodableCanonic<ErrorReason = Blame, ErrorCanonic = Blame>
        + Clone
        + PartialEq,
    UserSignature: EncodableKnownLength + DecodableCanonic<ErrorCanonic = Blame>,
{
    type ErrorReason = Blame;

    async fn decode<P>(
        producer: &mut P,
    ) -> Result<Self, DecodeError<P::Final, P::Error, Self::ErrorReason>>
    where
        P: BulkProducer<Item = u8> + ?Sized,
        Self: Sized,
    {
        let decoded: PossiblyValidWriteCapability<
            MCL,
            MCC,
            MPL,
            NamespacePublicKey,
            NamespaceSignature,
            UserPublicKey,
            UserSignature,
        > = producer.produce_decoded().await?;

        if decoded.is_valid() {
            return Ok(Self { inner: decoded });
        } else {
            Err(DecodeError::Other(Blame::TheirFault))
        }
    }
}

/// Implements decoding according to the [encode_mc_capability](https://willowprotocol.org/specs/encodings/index.html#encode_mc_capability) encoding function, and further errors if the decoded capability is a read capability.
impl<
    const MCL: usize,
    const MCC: usize,
    const MPL: usize,
    NamespacePublicKey,
    NamespaceSignature,
    UserPublicKey,
    UserSignature,
> DecodableCanonic
    for WriteCapability<
        MCL,
        MCC,
        MPL,
        NamespacePublicKey,
        NamespaceSignature,
        UserPublicKey,
        UserSignature,
    >
where
    NamespacePublicKey: Verifier<NamespaceSignature>
        + EncodableKnownLength
        + DecodableCanonic<ErrorCanonic = Blame>,
    NamespaceSignature: EncodableKnownLength + DecodableCanonic<ErrorCanonic = Blame>,
    UserPublicKey: Verifier<UserSignature>
        + EncodableKnownLength
        + DecodableCanonic<ErrorReason = Blame, ErrorCanonic = Blame>
        + Clone
        + PartialEq,
    UserSignature: EncodableKnownLength + DecodableCanonic<ErrorCanonic = Blame>,
{
    type ErrorCanonic = Blame;

    async fn decode_canonic<P>(
        producer: &mut P,
    ) -> Result<Self, DecodeError<P::Final, P::Error, Self::ErrorCanonic>>
    where
        P: BulkProducer<Item = u8> + ?Sized,
        Self: Sized,
    {
        let decoded: PossiblyValidWriteCapability<
            MCL,
            MCC,
            MPL,
            NamespacePublicKey,
            NamespaceSignature,
            UserPublicKey,
            UserSignature,
        > = producer.produce_decoded_canonic().await?;

        if decoded.is_valid() {
            return Ok(Self { inner: decoded });
        } else {
            Err(DecodeError::Other(Blame::TheirFault))
        }
    }
}
#[cfg(feature = "dev")]
impl<
    'a,
    const MCL: usize,
    const MCC: usize,
    const MPL: usize,
    NamespacePublicKey,
    NamespaceSignature,
    UserPublicKey,
    UserSignature,
> Arbitrary<'a>
    for WriteCapability<
        MCL,
        MCC,
        MPL,
        NamespacePublicKey,
        NamespaceSignature,
        UserPublicKey,
        UserSignature,
    >
where
    NamespacePublicKey: Arbitrary<'a> + Verifier<NamespaceSignature> + EncodableKnownLength,
    NamespaceSignature: Arbitrary<'a> + EncodableKnownLength,
    UserPublicKey: Arbitrary<'a> + Clone + Verifier<UserSignature> + EncodableKnownLength + PartialEq,
    UserSignature: Arbitrary<'a> + EncodableKnownLength,
{
    fn arbitrary(u: &mut arbitrary::Unstructured<'a>) -> arbitrary::Result<Self> {
        let inner_cap: PossiblyValidWriteCapability<
            MCL,
            MCC,
            MPL,
            NamespacePublicKey,
            NamespaceSignature,
            UserPublicKey,
            UserSignature,
        > = Arbitrary::arbitrary(u)?;

        if inner_cap.is_valid() {
            return Ok(Self { inner: inner_cap });
        } else {
            return Err(arbitrary::Error::IncorrectFormat);
        }

    }
}