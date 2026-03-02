use core::fmt;

#[cfg(feature = "dev")]
use arbitrary::Arbitrary;

use signature::{Keypair, Signer, Verifier};

use ufotofu::codec_prelude::*;

use willow_data_model::groupings::private_interest::{PrivateAreaContext, PrivateInterest};
use willow_data_model::prelude::*;

use crate::is_bitflagged;
use crate::raw::{
    AccessMode, Delegation, Genesis, InvalidCapability, PossiblyValidWriteCapability,
    owned_genesis_data_to_sign,
};

/// A [valid](https://willowprotocol.org/specs/meadowcap/index.html#cap_valid) write capability.
///
/// ```
/// # #[cfg(feature = "dev")]
/// use willow_data_model::{prelude::*, test_parameters::*};
/// use meadowcap::*;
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
/// assert_eq!(cap.receiver(), &Alfie);
///
/// cap.delegate(&AlfieSecret, Area::new_subspace_area(Alfie), Betty);
///
/// assert_eq!(cap.receiver(), &Betty);
/// # }
/// ```
#[derive(Clone, PartialEq, Eq, Hash)]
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
> core::fmt::Debug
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
    NamespacePublicKey: fmt::Debug,
    NamespaceSignature: fmt::Debug,
    UserPublicKey: fmt::Debug,
    UserSignature: fmt::Debug,
{
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("WriteCapability")
            .field("genesis", &self.inner.inner.genesis)
            .field("delegations", &self.inner.inner.delegations)
            .finish()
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
{
    /// Returns the [receiver](https://willowprotocol.org/specs/meadowcap/index.html#cap_receiver) of this capability.
    ///
    /// ```
    /// # #[cfg(feature = "dev")]
    /// use willow_data_model::{prelude::*, test_parameters::*};
    /// use meadowcap::*;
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
    /// use meadowcap::*;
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
    /// use meadowcap::{*, raw::Delegation};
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
    /// cap.delegate(&AlfieSecret, Area::new_subspace_area(Alfie), Betty);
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
    /// use meadowcap::{*, raw::*};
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
    /// use meadowcap::*;
    ///
    /// # #[cfg(feature = "dev")] {
    /// let owncap = WriteCapability::<
    ///     4, 4, 4,
    ///     TestNamespace,
    ///     TestNamespaceSignature,
    ///     TestSubspace,
    ///     TestSubspaceSignature,
    /// >::new_owned(&FamilySecret, Alfie);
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
    /// use meadowcap::{*, raw::Delegation};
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
    /// cap.delegate(&AlfieSecret, Area::new_subspace_area(Alfie), Betty);
    ///
    /// assert_eq!(cap.delegations().len(), 1);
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
    /// use meadowcap::*;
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
    NamespacePublicKey: Clone,
    UserPublicKey: EncodableKnownLength,
{
    /// Creates a new [owned](https://willowprotocol.org/specs/meadowcap/index.html#owned_capabilities) write capability with no delegations.
    ///
    /// ```
    /// # #[cfg(feature = "dev")]
    /// use willow_data_model::{prelude::*, test_parameters::*};
    /// use meadowcap::*;
    ///
    /// # #[cfg(feature = "dev")] {
    /// let cap = WriteCapability::<
    ///     4, 4, 4,
    ///     TestNamespace,
    ///     TestNamespaceSignature,
    ///     TestSubspace,
    ///     TestSubspaceSignature,
    /// >::new_owned(&FamilySecret, Alfie);
    ///
    /// assert!(cap.is_owned());
    /// assert_eq!(cap.receiver(), &Alfie);
    /// assert_eq!(cap.granted_namespace(), &Family);
    /// assert_eq!(cap.granted_area(), Area::full());
    /// assert!(cap.delegations().is_empty());
    /// # }
    /// ```
    pub fn new_owned<NamespaceKeypair>(keypair: &NamespaceKeypair, user_key: UserPublicKey) -> Self
    where
        NamespaceKeypair: Signer<NamespaceSignature> + Keypair<VerifyingKey = NamespacePublicKey>,
    {
        let data_to_sign = owned_genesis_data_to_sign(AccessMode::Write, &user_key);

        let initial_authorisation = keypair.sign(&data_to_sign[..]);

        Self {
            inner: PossiblyValidWriteCapability::new_owned(
                keypair.verifying_key(),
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
    /// use meadowcap::*;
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
    /// use meadowcap::{*, raw::Delegation};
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
    /// cap.delegate(&AlfieSecret, Area::new_subspace_area(Alfie), Betty);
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
    UserSignature: PartialEq,
{
    /// Returns the length of the longest common prefix of this capability's delegation chain and the given delegation chain.
    pub fn longest_common_delegation_prefix_len(
        &self,
        delegations: &[Delegation<MCL, MCC, MPL, UserPublicKey, UserSignature>],
    ) -> usize {
        let mut count = 0;

        while count < std::cmp::min(self.delegations().len(), delegations.len()) {
            if self.delegations()[count] == delegations[count] {
                count += 1;
            } else {
                break;
            }
        }

        count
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
    /// use meadowcap::*;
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
        T: Namespaced<NamespacePublicKey> + Coordinatelike<MCL, MCC, MPL, UserPublicKey> + ?Sized,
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
    UserPublicKey: Verifier<UserSignature> + EncodableKnownLength + PartialEq + Clone,
    UserSignature: EncodableKnownLength,
{
    /// Delegates this capability, returning an error if the resulting granted area would not be included in the previous granted area, or if the public key of the keypair was not the receiver of the capability pre-delegation.
    pub fn try_delegate<UserKeypair>(
        &mut self,
        keypair: &UserKeypair,
        new_area: Area<MCL, MCC, MPL, UserPublicKey>,
        new_receiver: UserPublicKey,
    ) -> Result<(), InvalidCapability>
    where
        UserKeypair: Signer<UserSignature> + Keypair<VerifyingKey = UserPublicKey>,
    {
        if !self.granted_area().wdm_includes_grouping(&new_area) {
            return Err(InvalidCapability);
        }

        let handover =
            self.inner
                .inner
                .create_handover(&new_area, &new_receiver, self.delegations().last());

        let prev_receiver = self.receiver();

        if prev_receiver != &keypair.verifying_key() {
            return Err(InvalidCapability);
        }

        let signature = keypair.sign(&handover);

        let delegation = Delegation {
            area: new_area,
            user: new_receiver,
            signature,
        };

        // We already performed all required checks, so we append directly to the vec of delegations.
        self.inner.inner.delegations.push(delegation);

        Ok(())
    }

    /// Delegates this capability, panicking if the resulting granted area would not be included in the previous granted area, or if the public key of the keypair was not the receiver of the capability pre-delegation.
    pub fn delegate<UserKeypair>(
        &mut self,
        keypair: &UserKeypair,
        new_area: Area<MCL, MCC, MPL, UserPublicKey>,
        new_receiver: UserPublicKey,
    ) where
        UserKeypair: Signer<UserSignature> + Keypair<VerifyingKey = UserPublicKey>,
    {
        self.try_delegate(keypair, new_area, new_receiver).unwrap()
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
        + DecodableCanonic<ErrorCanonic: Into<Blame>>,
    NamespaceSignature: EncodableKnownLength + DecodableCanonic<ErrorCanonic: Into<Blame>>,
    UserPublicKey: Verifier<UserSignature>
        + EncodableKnownLength
        + DecodableCanonic<ErrorReason: Into<Blame>, ErrorCanonic: Into<Blame>>
        + Clone
        + PartialEq,
    UserSignature: EncodableKnownLength + DecodableCanonic<ErrorCanonic: Into<Blame>>,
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
            Ok(Self { inner: decoded })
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
        + DecodableCanonic<ErrorCanonic: Into<Blame>>,
    NamespaceSignature: EncodableKnownLength + DecodableCanonic<ErrorCanonic: Into<Blame>>,
    UserPublicKey: Verifier<UserSignature>
        + EncodableKnownLength
        + DecodableCanonic<ErrorReason: Into<Blame>, ErrorCanonic: Into<Blame>>
        + Clone
        + PartialEq,
    UserSignature: EncodableKnownLength + DecodableCanonic<ErrorCanonic: Into<Blame>>,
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
            Ok(Self { inner: decoded })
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
    UserPublicKey:
        Arbitrary<'a> + Clone + Verifier<UserSignature> + EncodableKnownLength + PartialEq,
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
            Ok(Self { inner: inner_cap })
        } else {
            Err(arbitrary::Error::IncorrectFormat)
        }
    }
}

/// A pair of a prior [`WriteCapability`] and [`Entry`], used to encoded and decode [`WriteCapabilities`] privately.
#[derive(Clone, PartialEq, Debug)]
pub struct PriorCapEntryPair<
    const MCL: usize,
    const MCC: usize,
    const MPL: usize,
    NamespacePublicKey,
    NamespaceSignature,
    UserPublicKey,
    UserSignature,
    PayloadDigest,
> {
    /// The previous [`WriteCapability`] which was decoded.
    prior_cap: WriteCapability<
        MCL,
        MCC,
        MPL,
        NamespacePublicKey,
        NamespaceSignature,
        UserPublicKey,
        UserSignature,
    >,
    /// An entry included by the [`WriteCapability`] being privately encoded against.
    entry: Entry<MCL, MCC, MPL, NamespacePublicKey, UserPublicKey, PayloadDigest>,
}

impl<
    const MCL: usize,
    const MCC: usize,
    const MPL: usize,
    NamespacePublicKey,
    NamespaceSignature,
    UserPublicKey,
    UserSignature,
    PayloadDigest,
>
    PriorCapEntryPair<
        MCL,
        MCC,
        MPL,
        NamespacePublicKey,
        NamespaceSignature,
        UserPublicKey,
        UserSignature,
        PayloadDigest,
    >
{
    /// Returns a new [`PriorCapEntryPair`] with the given `prior_cap` and `entry`.
    pub fn new(
        prior_cap: WriteCapability<
            MCL,
            MCC,
            MPL,
            NamespacePublicKey,
            NamespaceSignature,
            UserPublicKey,
            UserSignature,
        >,
        entry: Entry<MCL, MCC, MPL, NamespacePublicKey, UserPublicKey, PayloadDigest>,
    ) -> Self {
        Self { prior_cap, entry }
    }

    /// Returns a [`WriteCapability`] which was previously encoded against..
    pub fn prior_cap(
        &self,
    ) -> &WriteCapability<
        MCL,
        MCC,
        MPL,
        NamespacePublicKey,
        NamespaceSignature,
        UserPublicKey,
        UserSignature,
    > {
        &self.prior_cap
    }

    /// Returns the entry included by the [`WriteCapability`] being privately encoded against.
    pub fn entry(&self) -> &Entry<MCL, MCC, MPL, NamespacePublicKey, UserPublicKey, PayloadDigest> {
        &self.entry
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
    PayloadDigest,
> Arbitrary<'a>
    for PriorCapEntryPair<
        MCL,
        MCC,
        MPL,
        NamespacePublicKey,
        NamespaceSignature,
        UserPublicKey,
        UserSignature,
        PayloadDigest,
    >
where
    NamespacePublicKey: Arbitrary<'a> + Verifier<NamespaceSignature> + EncodableKnownLength,
    NamespaceSignature: Arbitrary<'a> + EncodableKnownLength,
    UserPublicKey:
        Arbitrary<'a> + Clone + Verifier<UserSignature> + EncodableKnownLength + PartialEq,
    UserSignature: Arbitrary<'a> + EncodableKnownLength,
    PayloadDigest: Arbitrary<'a>,
{
    fn arbitrary(u: &mut arbitrary::Unstructured<'a>) -> arbitrary::Result<Self> {
        let prior_cap: WriteCapability<
            MCL,
            MCC,
            MPL,
            NamespacePublicKey,
            NamespaceSignature,
            UserPublicKey,
            UserSignature,
        > = Arbitrary::arbitrary(u)?;

        let entry: Entry<MCL, MCC, MPL, NamespacePublicKey, UserPublicKey, PayloadDigest> =
            Arbitrary::arbitrary(u)?;

        Ok(Self { prior_cap, entry })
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
    PayloadDigest,
>
    RelativeEncodable<
        PriorCapEntryPair<
            MCL,
            MCC,
            MPL,
            NamespacePublicKey,
            NamespaceSignature,
            UserPublicKey,
            UserSignature,
            PayloadDigest,
        >,
    >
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
    NamespacePublicKey: PartialEq,
    NamespaceSignature: Encodable + PartialEq,
    UserPublicKey: PartialEq + Clone + Encodable,
    UserSignature: PartialEq + Encodable,
{
    async fn relative_encode<C>(
        &self,
        rel: &PriorCapEntryPair<
            MCL,
            MCC,
            MPL,
            NamespacePublicKey,
            NamespaceSignature,
            UserPublicKey,
            UserSignature,
            PayloadDigest,
        >,
        consumer: &mut C,
    ) -> Result<(), C::Error>
    where
        C: BulkConsumer<Item = u8> + ?Sized,
    {
        let prior_cap = &rel.prior_cap;
        let entry = &rel.entry;

        let (shared, nice_hack) = match (self.genesis(), prior_cap.genesis()) {
            (Genesis::Communal(_), Genesis::Communal(_)) => {
                let shared = self.longest_common_delegation_prefix_len(prior_cap.delegations());
                (shared, shared + 1)
            }
            (Genesis::Owned(genesis), Genesis::Owned(prior_genesis)) => {
                if genesis.user_key != prior_genesis.user_key
                    || genesis.initial_authorisation != prior_genesis.initial_authorisation
                {
                    (0, 0)
                } else {
                    let shared = self.longest_common_delegation_prefix_len(prior_cap.delegations());
                    (shared, shared + 1)
                }
            }
            _ => (0, 0),
        };

        let mut header = 0;

        if self.is_owned() {
            header |= 0b1000_0000;
        }

        compact_u64::write_tag(&mut header, 3, 1, nice_hack as u64);
        compact_u64::write_tag(&mut header, 4, 4, self.delegations().len() as u64);

        consumer.consume(Left(header)).await?;

        compact_u64::cu64_encode(nice_hack as u64, 3, consumer).await?;
        compact_u64::cu64_encode(self.delegations().len() as u64, 4, consumer).await?;

        if let Genesis::Owned(owned_genesis) = self.genesis()
            && nice_hack == 0
        {
            owned_genesis.user_key.encode(consumer).await?;
            owned_genesis.initial_authorisation.encode(consumer).await?;
        }

        let mut prev_area = Area::new_subspace_area(entry.wdm_subspace_id().clone());

        for (i, del) in self.delegations().iter().enumerate() {
            if i < shared {
                continue;
            }

            let private_interest = PrivateInterest::new(
                entry.wdm_namespace_id(),
                Some(entry.wdm_subspace_id().clone()),
                entry.wdm_path().clone(),
            );

            let ctx = if i == 0 {
                PrivateAreaContext::new(
                    private_interest,
                    Area::new_subspace_area(entry.wdm_subspace_id().clone()),
                )
                .unwrap()
            } else {
                PrivateAreaContext::new(private_interest, prev_area).unwrap()
            };

            prev_area = del.area.clone();

            del.area.relative_encode(&ctx, consumer).await?;
            del.user.encode(consumer).await?;
            del.signature.encode(consumer).await?;
        }

        Ok(())
    }

    /// Returns false if the relative entry's namespace is not `self`'s [granted area](https://willowprotocol.org/specs/meadowcap/index.html#communal_cap_granted_namespace), or if the relative entry is not included by `self`'s [granted area](https://willowprotocol.org/specs/meadowcap/index.html#communal_cap_granted_area).
    fn can_be_encoded_relative_to(
        &self,
        rel: &PriorCapEntryPair<
            MCL,
            MCC,
            MPL,
            NamespacePublicKey,
            NamespaceSignature,
            UserPublicKey,
            UserSignature,
            PayloadDigest,
        >,
    ) -> bool {
        self.granted_namespace() == rel.entry.wdm_namespace_id()
            && self.granted_area().wdm_includes(&rel.entry)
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
    PayloadDigest,
>
    RelativeDecodable<
        PriorCapEntryPair<
            MCL,
            MCC,
            MPL,
            NamespacePublicKey,
            NamespaceSignature,
            UserPublicKey,
            UserSignature,
            PayloadDigest,
        >,
    >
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
    NamespacePublicKey: Clone + EncodableKnownLength + Verifier<NamespaceSignature> + PartialEq,
    NamespaceSignature: Decodable + EncodableKnownLength + Clone,
    UserPublicKey: PartialEq + Decodable + Clone + EncodableKnownLength + Verifier<UserSignature>,
    UserSignature: Clone + Decodable + EncodableKnownLength,
{
    type ErrorReason = Blame;

    async fn relative_decode<P>(
        rel: &PriorCapEntryPair<
            MCL,
            MCC,
            MPL,
            NamespacePublicKey,
            NamespaceSignature,
            UserPublicKey,
            UserSignature,
            PayloadDigest,
        >,
        producer: &mut P,
    ) -> Result<Self, DecodeError<P::Final, P::Error, Self::ErrorReason>>
    where
        P: BulkProducer<Item = u8> + ?Sized,
        Self: Sized,
    {
        let header = producer.produce_item().await?;

        let nice_hack = compact_u64::cu64_decode(header, 3, 1, producer)
            .await
            .map_err(|err| err.map_other(|_| Blame::TheirFault))?;

        let del_len = compact_u64::cu64_decode(header, 4, 4, producer)
            .await
            .map_err(|err| err.map_other(|_| Blame::TheirFault))?;

        let prior_cap = &rel.prior_cap;
        let entry = &rel.entry;

        let mut decoded_cap = if is_bitflagged(header, 0) {
            let user_key = if nice_hack == 0 {
                UserPublicKey::decode(producer)
                    .await
                    .map_err(|err| err.map_other(|_| Blame::TheirFault))?
            } else {
                match prior_cap.genesis() {
                    Genesis::Communal(_) => {
                        return Err(DecodeError::Other(Blame::OurFault));
                    }
                    Genesis::Owned(owned_genesis) => owned_genesis.user_key.clone(),
                }
            };

            let initial_authorisation = if nice_hack == 0 {
                NamespaceSignature::decode(producer)
                    .await
                    .map_err(|err| err.map_other(|_| Blame::TheirFault))
                    .map(Some)?
            } else {
                None
            };

            let init_auth_to_use = match prior_cap.genesis() {
                Genesis::Communal(_) => {
                    if let Some(init_auth) = initial_authorisation {
                        Ok(init_auth)
                    } else {
                        Err(DecodeError::Other(Blame::OurFault))
                    }
                }
                Genesis::Owned(owned_genesis) => {
                    if let Some(init_auth) = initial_authorisation {
                        Ok(init_auth)
                    } else {
                        Ok(owned_genesis.initial_authorisation.clone())
                    }
                }
            }?;

            PossiblyValidWriteCapability::new_owned(
                entry.wdm_namespace_id().clone(),
                user_key,
                init_auth_to_use,
            )
        } else {
            PossiblyValidWriteCapability::new_communal(
                entry.wdm_namespace_id().clone(),
                entry.wdm_subspace_id().clone(),
            )
        };

        if del_len > 0 {
            let how_many_shared = nice_hack.saturating_sub(1);

            for (i, del) in prior_cap.delegations().iter().enumerate() {
                if (i as u64) < how_many_shared {
                    decoded_cap
                        .try_append_delegation(del.clone())
                        .map_err(|_| DecodeError::Other(Blame::TheirFault))?;
                }
            }

            let how_many_to_decode = del_len
                .checked_sub(how_many_shared)
                .ok_or(DecodeError::Other(Blame::TheirFault))?;

            let mut prev_area = Area::new_subspace_area(entry.wdm_subspace_id().clone());

            for _i in 0..how_many_to_decode {
                let private_interest = PrivateInterest::new(
                    entry.wdm_namespace_id().clone(),
                    Some(entry.wdm_subspace_id().clone()),
                    entry.wdm_path().clone(),
                );

                let ctx_to_use = PrivateAreaContext::new(private_interest, prev_area).unwrap();

                let area = Area::relative_decode(&ctx_to_use, producer)
                    .await
                    .map_err(|err| err.map_other(|_| Blame::TheirFault))?;

                prev_area = area.clone();

                let user = UserPublicKey::decode(producer)
                    .await
                    .map_err(|err| err.map_other(|_| Blame::TheirFault))?;

                let signature = UserSignature::decode(producer)
                    .await
                    .map_err(|err| err.map_other(|_| Blame::TheirFault))?;

                let delegation = Delegation {
                    area,
                    user,
                    signature,
                };

                decoded_cap
                    .try_append_delegation(delegation)
                    .map_err(|_| DecodeError::Other(Blame::TheirFault))?;
            }
        };

        if !decoded_cap.includes(entry) {
            return Err(DecodeError::Other(Blame::OurFault));
        }

        decoded_cap
            .into_write_capability()
            .map_err(|_| DecodeError::Other(Blame::TheirFault))
    }
}
