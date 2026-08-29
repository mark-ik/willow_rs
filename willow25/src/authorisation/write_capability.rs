use core::fmt;

#[cfg(feature = "dev")]
use arbitrary::Arbitrary;

#[cfg(feature = "dev")]
use ed25519_dalek::{SecretKey, SigningKey};
use signature::{Keypair, Signer};
use ufotofu::codec_prelude::*;

#[cfg(feature = "dev")]
use crate::authorisation::raw::RawCapability;
use crate::{
    authorisation::raw::{
        AccessMode, Delegation, Genesis, InvalidCapability, PossiblyValidWriteCapability,
        owned_genesis_data_to_sign,
    },
    groupings::private_context::{PrivateAreaContext, PrivateInterest},
    is_bitflagged,
    prelude::*,
};

/// A [valid](https://willowprotocol.org/specs/meadowcap/index.html#cap_valid) write capability.
///
/// ```
/// use rand::rngs::OsRng;
/// use willow25::{prelude::*, authorisation::*};
///
/// # #[cfg(feature = "dev")] {
/// let mut csprng = OsRng;
/// let (subspace_id, secret) = randomly_generate_subspace(&mut csprng);
/// let namespace_id = NamespaceId::from_bytes(&[17; 32]);
///
/// let mut cap = WriteCapability::new_communal(
///     namespace_id,
///     subspace_id.clone(),
/// );
///
/// assert_eq!(cap.receiver(), &subspace_id);
///
/// let new_receiver = SubspaceId::from_bytes(&[18; 32]);
///
/// cap.delegate(&secret, Area::new_subspace_area(subspace_id), new_receiver.clone());
///
/// assert_eq!(cap.receiver(), &new_receiver);
/// # }
/// ```
#[derive(Clone, PartialEq, Eq)]
pub struct WriteCapability {
    pub(crate) inner: PossiblyValidWriteCapability,
}

impl fmt::Debug for WriteCapability {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("WriteCapability")
            .field("genesis", &self.inner.inner.genesis)
            .field("delegations", &self.inner.inner.delegations)
            .finish()
    }
}

impl WriteCapability {
    /// Returns the [receiver](https://willowprotocol.org/specs/meadowcap/index.html#cap_receiver) of this capability.
    ///
    /// ```
    /// use willow25::{prelude::*, authorisation::*};
    ///
    /// # #[cfg(feature = "dev")] {
    /// let namespace_id = NamespaceId::from_bytes(&[16; 32]);
    /// let subspace_id = SubspaceId::from_bytes(&[17; 32]);
    ///
    /// let cap = WriteCapability::new_communal(namespace_id, subspace_id.clone());
    ///
    /// assert_eq!(cap.receiver(), &subspace_id);
    /// # }
    /// ```
    pub fn receiver(&self) -> &SubspaceId {
        self.inner.receiver()
    }

    /// Returns the [namespace id to which this grants access](https://willowprotocol.org/specs/meadowcap/index.html#cap_granted_namespace).
    ///
    /// ```
    /// use willow25::{prelude::*, authorisation::*};
    ///
    /// # #[cfg(feature = "dev")] {
    /// let namespace_id = NamespaceId::from_bytes(&[16; 32]);
    /// let subspace_id = SubspaceId::from_bytes(&[17; 32]);
    ///
    /// let cap = WriteCapability::new_communal(namespace_id.clone(), subspace_id);
    ///
    /// assert_eq!(cap.granted_namespace(), &namespace_id);
    /// # }
    /// ```
    pub fn granted_namespace(&self) -> &NamespaceId {
        self.inner.granted_namespace()
    }

    /// Returns a reference to the [area to which this grants access](https://willowprotocol.org/specs/meadowcap/index.html#cap_granted_area), or `None` if there is no delegation step which restricts the initial area.
    ///
    /// This method is slightly inconvenient to work with (you need special logic if there are no delegation steps), but it is efficient because it never explicitly creates a new area value. For the more convenient version, see [`granted_area`](WriteCapability::granted_area).
    ///
    /// ```
    /// use rand::rngs::OsRng;
    /// use willow25::{prelude::*, authorisation::*};
    ///
    /// # #[cfg(feature = "dev")] {
    /// let mut csprng = OsRng;
    /// let (subspace_id, secret) = randomly_generate_subspace(&mut csprng);
    /// let namespace_id = NamespaceId::from_bytes(&[17; 32]);
    ///
    /// let mut cap = WriteCapability::new_communal(
    ///     namespace_id,
    ///     subspace_id.clone(),
    /// );
    ///
    /// assert_eq!(cap.granted_area_ref(), None);
    ///
    /// let new_receiver = SubspaceId::from_bytes(&[18; 32]);
    ///
    /// cap.delegate(&secret, Area::new_subspace_area(subspace_id.clone()), new_receiver.clone());
    ///
    /// assert_eq!(cap.granted_area_ref(), Some(&Area::new_subspace_area(subspace_id)));
    /// # }
    /// ```
    pub fn granted_area_ref(&self) -> Option<&Area> {
        self.inner.granted_area_ref()
    }

    /// Returns the [`Genesis`] of this capability.
    ///
    /// ```
    /// use willow25::{prelude::*, authorisation::*, authorisation::raw::AccessMode};
    ///
    /// # #[cfg(feature = "dev")] {
    /// let namespace_id = NamespaceId::from_bytes(&[16; 32]);
    /// let subspace_id = SubspaceId::from_bytes(&[17; 32]);
    ///
    /// let mut cap = WriteCapability::new_communal(namespace_id.clone(), subspace_id.clone());
    ///
    /// let genesis = cap.genesis();
    ///
    /// assert_eq!(genesis.access_mode(), AccessMode::Write);
    /// assert_eq!(genesis.namespace_key(), &namespace_id);
    /// assert_eq!(genesis.user_key(), &subspace_id);
    /// # }
    /// ```
    pub fn genesis(&self) -> &Genesis {
        self.inner.genesis()
    }

    /// Returns `true` if and only if this is an owned capability.
    ///
    /// ```
    /// use rand::rngs::OsRng;
    /// use willow25::{prelude::*, authorisation::*};
    ///
    /// # #[cfg(feature = "dev")] {
    /// let mut csprng = OsRng;
    /// let (namespace_id, secret) = randomly_generate_namespace(&mut csprng);
    /// let subspace_id = SubspaceId::from_bytes(&[17; 32]);
    ///
    /// let mut owncap = WriteCapability::new_owned(
    ///     &secret,
    ///     subspace_id.clone(),
    /// );
    ///
    /// assert!(owncap.is_owned());
    ///
    /// let comcap = WriteCapability::new_communal(namespace_id.clone(), subspace_id);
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
    /// use rand::rngs::OsRng;
    /// use willow25::{prelude::*, authorisation::*};
    ///
    /// # #[cfg(feature = "dev")] {
    /// let mut csprng = OsRng;
    /// let (subspace_id, secret) = randomly_generate_subspace(&mut csprng);
    /// let namespace_id = NamespaceId::from_bytes(&[17; 32]);
    ///
    /// let mut cap = WriteCapability::new_communal(
    ///     namespace_id,
    ///     subspace_id.clone(),
    /// );
    ///
    /// assert!(cap.delegations().is_empty());
    ///
    /// let new_receiver = SubspaceId::from_bytes(&[18; 32]);
    /// cap.delegate(&secret, Area::new_subspace_area(subspace_id.clone()), new_receiver.clone());
    ///
    /// assert_eq!(cap.delegations().len(), 1);
    /// # }
    /// ```
    pub fn delegations(&self) -> &[Delegation] {
        self.inner.delegations()
    }

    /// Creates a new [communal](https://willowprotocol.org/specs/meadowcap/index.html#communal_capabilities) write capability with no delegations.
    ///
    /// ```
    /// use willow25::{prelude::*, authorisation::*};
    ///
    /// # #[cfg(feature = "dev")] {
    /// let namespace_id = NamespaceId::from_bytes(&[16; 32]);
    /// let subspace_id = SubspaceId::from_bytes(&[17; 32]);
    ///
    /// let cap = WriteCapability::new_communal(namespace_id.clone(), subspace_id.clone());
    ///
    /// assert!(!cap.is_owned());
    /// assert_eq!(cap.receiver(), &subspace_id);
    /// assert_eq!(cap.granted_namespace(), &namespace_id);
    /// assert_eq!(cap.granted_area(), Area::new_subspace_area(subspace_id));
    /// assert!(cap.delegations().is_empty());
    /// # }
    /// ```
    pub fn new_communal(namespace_key: NamespaceId, user_key: SubspaceId) -> Self {
        Self {
            inner: PossiblyValidWriteCapability::new_communal(namespace_key, user_key),
        }
    }

    /// Creates a new [owned](https://willowprotocol.org/specs/meadowcap/index.html#owned_capabilities) write capability with no delegations.
    ///
    /// ```
    /// use rand::rngs::OsRng;
    /// use willow25::{prelude::*, authorisation::*};
    ///
    /// # #[cfg(feature = "dev")] {
    /// let mut csprng = OsRng;
    /// let (namespace_id, secret) = randomly_generate_namespace(&mut csprng);
    /// let subspace_id = SubspaceId::from_bytes(&[17; 32]);
    ///
    /// let mut cap = WriteCapability::new_owned(
    ///     &secret,
    ///     subspace_id.clone(),
    /// );
    ///
    /// assert!(cap.is_owned());
    /// assert_eq!(cap.receiver(), &subspace_id);
    /// assert_eq!(cap.granted_namespace(), &namespace_id);
    /// assert_eq!(cap.granted_area(), Area::full());
    /// assert!(cap.delegations().is_empty());
    /// # }
    /// ```
    pub fn new_owned<NamespaceKeypair>(keypair: &NamespaceKeypair, user_key: SubspaceId) -> Self
    where
        NamespaceKeypair: Signer<NamespaceSignature> + Keypair<VerifyingKey = NamespaceId>,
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

    /// Returns whether the given area is contained in the [granted area](WriteCapability::granted_area_ref) of this capability.
    ///
    /// ```
    /// use willow25::{prelude::*, authorisation::*};
    ///
    /// # #[cfg(feature = "dev")] {
    /// let namespace_id = NamespaceId::from_bytes(&[16; 32]);
    /// let subspace_id = SubspaceId::from_bytes(&[17; 32]);
    ///
    /// let cap = WriteCapability::new_communal(namespace_id.clone(), subspace_id.clone());
    ///
    /// assert!(cap.includes_area(&Area::new_subspace_area(subspace_id)));
    /// assert!(!cap.includes_area(&Area::full()));
    /// # }
    /// ```
    pub fn includes_area(&self, area: &Area) -> bool {
        self.inner.includes_area(area)
    }

    /// Returns by value the [area to which this grants access](https://willowprotocol.org/specs/meadowcap/index.html#cap_granted_area).
    ///
    /// Prefer using [`includes`](WriteCapability::includes), [`includes_area`](WriteCapability::includes_area) or [`granted_area_ref`](WriteCapability::granted_area_ref) whenever applicable, as these are more efficient.
    ///
    /// ```
    /// use rand::rngs::OsRng;
    /// use willow25::{prelude::*, authorisation::*};
    ///
    /// # #[cfg(feature = "dev")] {
    /// let mut csprng = OsRng;
    /// let (namespace_id, namespace_secret) = randomly_generate_namespace(&mut csprng);
    /// let (subspace_id, subspace_secret) = randomly_generate_subspace(&mut csprng);
    ///
    /// let mut cap = WriteCapability::new_owned(
    ///     &namespace_secret,
    ///     subspace_id.clone(),
    /// );
    ///
    /// assert_eq!(cap.granted_area(), Area::full());
    ///
    /// let new_receiver = SubspaceId::from_bytes(&[18; 32]);
    /// cap.delegate(&subspace_secret, Area::new_subspace_area(subspace_id.clone()), new_receiver.clone());
    ///
    /// assert_eq!(cap.granted_area(), Area::new_subspace_area(subspace_id));
    /// # }
    /// ```
    pub fn granted_area(&self) -> Area {
        self.inner.granted_area()
    }

    /// Returns whether the given [namespaced](Namespaced) [coordinate](Coordinatelike) is covered by this capability.
    ///
    /// ```
    /// use willow25::prelude::*;
    /// use willow25::authorisation::raw::*;
    ///
    /// # #[cfg(feature = "dev")] {
    /// let namespace_id = NamespaceId::from_bytes(&[16; 32]);
    /// let subspace_id = SubspaceId::from_bytes(&[17; 32]);
    ///
    /// let mut cap = WriteCapability::new_communal(namespace_id.clone(), subspace_id.clone());
    ///
    /// let included_entry = Entry::builder()
    ///     .namespace_id(namespace_id.clone())
    ///     .subspace_id(subspace_id.clone())
    ///     .path(path!(""))
    ///     .timestamp(12345)
    ///     .payload(b"hi")
    ///     .build();
    ///
    /// let outer_entry = Entry::prefilled_builder(&included_entry)
    ///     .subspace_id(SubspaceId::from_bytes(&[18; 32]))
    ///     .build();
    ///
    /// assert!(cap.includes(&included_entry));
    /// assert!(!cap.includes(&outer_entry));
    /// # }
    /// ```
    pub fn includes<T>(&self, t: &T) -> bool
    where
        T: Namespaced + Coordinatelike + ?Sized,
    {
        self.inner.includes(t)
    }

    /// Delegates this capability, returning an error if the resulting granted area would not be included in the previous granted area, or if the public key of the keypair was not the receiver of the capability pre-delegation.
    ///
    /// ```
    /// use rand::rngs::OsRng;
    /// use willow25::{prelude::*, authorisation::*};
    ///
    /// # #[cfg(feature = "dev")] {
    /// let mut csprng = OsRng;
    /// let (subspace_id, secret) = randomly_generate_subspace(&mut csprng);
    /// let (_subspace_id2, secret2) = randomly_generate_subspace(&mut csprng);
    /// let namespace_id = NamespaceId::from_bytes(&[17; 32]);
    /// let new_receiver = SubspaceId::from_bytes(&[18; 32]);
    ///
    /// let mut cap = WriteCapability::new_communal(
    ///     namespace_id,
    ///     subspace_id.clone(),
    /// );
    ///
    /// // Trying to delegate with an invalid secret fails.
    /// assert!(
    ///     cap.try_delegate(
    ///         &secret2,
    ///         Area::new_subspace_area(subspace_id.clone()),
    ///         new_receiver.clone(),
    ///     ).is_err()
    /// );
    ///
    /// // Trying to delegate to a greater area fails.
    /// assert!(
    ///     cap.try_delegate(
    ///         &secret,
    ///         Area::full(),
    ///         new_receiver.clone(),
    ///     ).is_err()
    /// );
    ///
    /// // Delegating with the correct secret and to a contained area succeeds.
    /// assert!(
    ///     cap.try_delegate(
    ///         &secret,
    ///         Area::new_subspace_area(subspace_id.clone()),
    ///         new_receiver.clone(),
    ///     ).is_ok()
    /// );
    /// # }
    /// ```
    pub fn try_delegate<UserKeypair>(
        &mut self,
        keypair: &UserKeypair,
        new_area: Area,
        new_receiver: SubspaceId,
    ) -> Result<(), InvalidCapability>
    where
        UserKeypair: Signer<SubspaceSignature> + Keypair<VerifyingKey = SubspaceId>,
    {
        if !self.granted_area().includes_grouping(&new_area) {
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
    ///
    /// ```
    /// use rand::rngs::OsRng;
    /// use willow25::{prelude::*, authorisation::*};
    ///
    /// # #[cfg(feature = "dev")] {
    /// let mut csprng = OsRng;
    /// let (subspace_id, secret) = randomly_generate_subspace(&mut csprng);
    /// let namespace_id = NamespaceId::from_bytes(&[17; 32]);
    /// let new_receiver = SubspaceId::from_bytes(&[18; 32]);
    ///
    /// let mut cap = WriteCapability::new_communal(
    ///     namespace_id,
    ///     subspace_id.clone(),
    /// );
    ///
    /// // This works =)
    /// cap.delegate(
    ///     &secret,
    ///     Area::new_subspace_area(subspace_id.clone()),
    ///     new_receiver.clone(),
    /// );
    /// # }
    /// ```
    ///
    /// ```should_panic
    /// use rand::rngs::OsRng;
    /// use willow25::{prelude::*, authorisation::*};
    ///
    /// # #[cfg(not(feature = "dev"))] {panic!()}
    /// # #[cfg(feature = "dev")] {
    /// let mut csprng = OsRng;
    /// let (subspace_id, secret) = randomly_generate_subspace(&mut csprng);
    /// let (_subspace_id2, secret2) = randomly_generate_subspace(&mut csprng);
    /// let namespace_id = NamespaceId::from_bytes(&[17; 32]);
    /// let new_receiver = SubspaceId::from_bytes(&[18; 32]);
    ///
    /// let mut cap = WriteCapability::new_communal(
    ///     namespace_id,
    ///     subspace_id.clone(),
    /// );
    ///
    /// // Delegating with an invalid secret panics.
    /// cap.delegate(
    ///     &secret2,
    ///     Area::new_subspace_area(subspace_id.clone()),
    ///     new_receiver.clone(),
    /// );
    /// # }
    /// ```
    ///
    /// ```should_panic
    /// use rand::rngs::OsRng;
    /// use willow25::{prelude::*, authorisation::*};
    ///
    /// # #[cfg(not(feature = "dev"))] {panic!()}
    /// # #[cfg(feature = "dev")] {
    /// let mut csprng = OsRng;
    /// let (subspace_id, secret) = randomly_generate_subspace(&mut csprng);
    /// let namespace_id = NamespaceId::from_bytes(&[17; 32]);
    /// let new_receiver = SubspaceId::from_bytes(&[18; 32]);
    ///
    /// let mut cap = WriteCapability::new_communal(
    ///     namespace_id,
    ///     subspace_id.clone(),
    /// );
    ///
    /// // Delegating to a greater area panics.
    /// cap.delegate(
    ///     &secret,
    ///     Area::full(),
    ///     new_receiver.clone(),
    /// );
    /// # }
    /// ```
    pub fn delegate<UserKeypair>(
        &mut self,
        keypair: &UserKeypair,
        new_area: Area,
        new_receiver: SubspaceId,
    ) where
        UserKeypair: Signer<SubspaceSignature> + Keypair<VerifyingKey = SubspaceId>,
    {
        self.try_delegate(keypair, new_area, new_receiver).unwrap()
    }
}

impl WriteCapability {
    /// Returns the length of the longest common prefix of this capability's delegation chain and the given delegation chain.
    pub fn longest_common_delegation_prefix_len(&self, delegations: &[Delegation]) -> usize {
        let mut count = 0;

        while count < core::cmp::min(self.delegations().len(), delegations.len()) {
            if self.delegations()[count] == delegations[count] {
                count += 1;
            } else {
                break;
            }
        }

        count
    }
}

/// Implements encoding according to the [encode_mc_capability](https://willowprotocol.org/specs/encodings/index.html#encode_mc_capability) encoding function.
impl Encodable for WriteCapability {
    async fn encode<C>(&self, consumer: &mut C) -> Result<(), C::Error>
    where
        C: BulkConsumer<Item = u8> + ?Sized,
    {
        self.inner.encode(consumer).await
    }
}

impl EncodableKnownLength for WriteCapability {
    fn len_of_encoding(&self) -> usize {
        self.inner.len_of_encoding()
    }
}

/// Implements decoding according to the [EncodeMcCapability](https://willowprotocol.org/specs/encodings/index.html#EncodeMcCapability) encoding relation, and further errors if the decoded capability is a write capability.
impl Decodable for WriteCapability {
    type ErrorReason = Blame;

    async fn decode<P>(
        producer: &mut P,
    ) -> Result<Self, DecodeError<P::Final, P::Error, Self::ErrorReason>>
    where
        P: BulkProducer<Item = u8> + ?Sized,
        Self: Sized,
    {
        let decoded: PossiblyValidWriteCapability = producer.produce_decoded().await?;

        if decoded.is_valid() {
            Ok(Self { inner: decoded })
        } else {
            Err(DecodeError::Other(Blame::TheirFault))
        }
    }
}

/// Implements decoding according to the [encode_mc_capability](https://willowprotocol.org/specs/encodings/index.html#encode_mc_capability) encoding function, and further errors if the decoded capability is a write capability.
impl DecodableCanonic for WriteCapability {
    type ErrorCanonic = Blame;

    async fn decode_canonic<P>(
        producer: &mut P,
    ) -> Result<Self, DecodeError<P::Final, P::Error, Self::ErrorCanonic>>
    where
        P: BulkProducer<Item = u8> + ?Sized,
        Self: Sized,
    {
        let decoded: PossiblyValidWriteCapability = producer.produce_decoded_canonic().await?;

        if decoded.is_valid() {
            Ok(Self { inner: decoded })
        } else {
            Err(DecodeError::Other(Blame::TheirFault))
        }
    }
}

#[cfg(feature = "dev")]
const MAX_DELEGATIONS_COUNT_IN_ARBITRARY: u8 = 3;

impl WriteCapability {
    #[cfg(feature = "dev")]
    pub(crate) fn arbitrary_with_receiver<'a>(
        u: &mut arbitrary::Unstructured<'a>,
    ) -> arbitrary::Result<(Self, SigningKey)> {
        let (genesis, first_receiver) = Genesis::arbitrary_with_receiver(u)?;

        if genesis.access_mode() == AccessMode::Read {
            return Err(arbitrary::Error::IncorrectFormat);
        }

        let delegation_count: u8 = Arbitrary::arbitrary(u)?;
        let delegation_count =
            (delegation_count % (MAX_DELEGATIONS_COUNT_IN_ARBITRARY + 1)) as usize;

        let mut cap = WriteCapability {
            inner: PossiblyValidWriteCapability {
                inner: RawCapability {
                    genesis,
                    delegations: vec![],
                },
            },
        };

        debug_assert!(cap.inner.is_valid());

        let mut signing_key = first_receiver;

        for _ in 0..delegation_count {
            let sk: SecretKey = Arbitrary::arbitrary(u)?;
            let new_signing_key = SigningKey::from_bytes(&sk);

            let area = arbitrary_area_in_area(&cap.granted_area(), u)?;

            cap.try_delegate(
                &SubspaceSecret::from(signing_key.clone()),
                area,
                SubspaceId::from_bytes(new_signing_key.verifying_key().as_bytes()),
            )
            .map_err(|_| arbitrary::Error::IncorrectFormat)?;

            signing_key = new_signing_key;
        }

        Ok((cap, signing_key))
    }

    #[cfg(feature = "dev")]
    pub(crate) fn size_hint_with_receiver(depth: usize) -> (usize, Option<usize>) {
        let genesis_hint = Genesis::size_hint_with_receiver(depth);

        let single_delegation_hint =
            arbitrary::size_hint::and(SecretKey::size_hint(depth), size_hint_area_in_area(depth));

        let many_delegation_hints = (
            single_delegation_hint.0,
            single_delegation_hint
                .1
                .map(|max| MAX_DELEGATIONS_COUNT_IN_ARBITRARY as usize * max),
        );

        arbitrary::size_hint::or(
            genesis_hint,
            arbitrary::size_hint::and_all(&[
                genesis_hint,
                u8::size_hint(depth),
                many_delegation_hints,
            ]),
        )
    }
}

#[cfg(feature = "dev")]
impl<'a> Arbitrary<'a> for WriteCapability {
    fn arbitrary(u: &mut arbitrary::Unstructured<'a>) -> arbitrary::Result<Self> {
        Self::arbitrary_with_receiver(u).map(|(val, _sk)| val)
    }

    fn size_hint(depth: usize) -> (usize, Option<usize>) {
        Self::size_hint_with_receiver(depth)
    }
}

/// A pair of a prior [`WriteCapability`] and [`Entry`], used to encoded and decode [`WriteCapability`] values privately.
#[derive(Clone, PartialEq, Debug)]
pub struct PriorCapEntryPair {
    /// The previous [`WriteCapability`] which was decoded.
    prior_cap: WriteCapability,
    /// An entry included by the [`WriteCapability`] being privately encoded against.
    entry: Entry,
}

impl PriorCapEntryPair {
    /// Returns a new [`PriorCapEntryPair`] with the given `prior_cap` and `entry`.
    pub fn new(prior_cap: WriteCapability, entry: Entry) -> Self {
        Self { prior_cap, entry }
    }

    /// Returns a [`WriteCapability`] which was previously encoded against..
    pub fn prior_cap(&self) -> &WriteCapability {
        &self.prior_cap
    }

    /// Returns the entry included by the [`WriteCapability`] being privately encoded against.
    pub fn entry(&self) -> &Entry {
        &self.entry
    }
}

#[cfg(feature = "dev")]
impl<'a> Arbitrary<'a> for PriorCapEntryPair {
    fn arbitrary(u: &mut arbitrary::Unstructured<'a>) -> arbitrary::Result<Self> {
        let prior_cap: WriteCapability = Arbitrary::arbitrary(u)?;

        let entry: Entry = Arbitrary::arbitrary(u)?;

        Ok(Self { prior_cap, entry })
    }
}

/// Implements relative encoding according to the [EncodeCommunalCapabilityRelative](https://willowprotocol.org/specs/encodings/index.html#encsec_EncodeCommunalCapabilityRelative)  and [EncodeOwnedCapabilityRelative](https://willowprotocol.org/specs/encodings/index.html#encsec_EncodeOwnedCapabilityRelative) encoding functions.
impl RelativeEncodable<PriorCapEntryPair> for WriteCapability {
    async fn relative_encode<C>(
        &self,
        rel: &PriorCapEntryPair,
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

        let mut prev_area = Area::new_subspace_area(entry.subspace_id().clone());

        for (i, del) in self.delegations().iter().enumerate() {
            if i < shared {
                continue;
            }

            let private_interest = PrivateInterest::new(
                entry.namespace_id().clone(),
                Some(entry.subspace_id().clone()),
                entry.path().clone(),
            );

            let ctx = if i == 0 {
                PrivateAreaContext::new(
                    private_interest,
                    Area::new_subspace_area(entry.subspace_id().clone()),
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
    fn can_be_encoded_relative_to(&self, rel: &PriorCapEntryPair) -> bool {
        self.includes(&rel.entry)
    }
}

/// Implements relative decoding according to the [EncodeCommunalCapabilityRelative](https://willowprotocol.org/specs/encodings/index.html#encsec_EncodeCommunalCapabilityRelative)  and [EncodeOwnedCapabilityRelative](https://willowprotocol.org/specs/encodings/index.html#encsec_EncodeOwnedCapabilityRelative) encoding functions.
impl RelativeDecodable<PriorCapEntryPair> for WriteCapability {
    type ErrorReason = Blame;

    async fn relative_decode<P>(
        rel: &PriorCapEntryPair,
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

        if nice_hack != 0 {
            let shared = nice_hack - 1;

            if shared > del_len || shared > (prior_cap.delegations().len() as u64) {
                return Err(DecodeError::Other(Blame::TheirFault));
            }
        }

        let mut decoded_cap = if is_bitflagged(header, 0) {
            // In this branch, we are decoding an owned capability.
            let (user_key, initial_authorisation) = if nice_hack == 0 {
                // In this branch, the encoding claims to be relative to a communal capability.

                let user_key = SubspaceId::decode(producer)
                    .await
                    .map_err(|err| err.map_other(|_| Blame::TheirFault))?;

                let initial_authorisation = NamespaceSignature::decode(producer)
                    .await
                    .map_err(|err| err.map_other(|_| Blame::TheirFault))?;

                (user_key, initial_authorisation)
            } else {
                // In this branch, the encoding claims to be relative to an owned capability.

                match prior_cap.genesis() {
                    Genesis::Communal(_) => {
                        // "They" claimed to have encoded relative to an owned capability, despite us (assumedly correctly) decoding against a communal capability.
                        return Err(DecodeError::Other(Blame::TheirFault));
                    }
                    Genesis::Owned(owned_genesis) => (
                        owned_genesis.user_key.clone(),
                        owned_genesis.initial_authorisation.clone(),
                    ),
                }
            };

            PossiblyValidWriteCapability::new_owned(
                entry.namespace_id().clone(),
                user_key,
                initial_authorisation,
            )
        } else {
            // In this branch, we are decoding a communal capability.
            PossiblyValidWriteCapability::new_communal(
                entry.namespace_id().clone(),
                entry.subspace_id().clone(),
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

            let mut prev_area = Area::new_subspace_area(entry.subspace_id().clone());

            for _i in 0..how_many_to_decode {
                let private_interest = PrivateInterest::new(
                    entry.namespace_id().clone(),
                    Some(entry.subspace_id().clone()),
                    entry.path().clone(),
                );

                let ctx_to_use = PrivateAreaContext::new(private_interest, prev_area)
                    .map_err(|_| DecodeError::Other(Blame::TheirFault))?;

                let area = Area::relative_decode(&ctx_to_use, producer)
                    .await
                    .map_err(|err| err.map_other(|_| Blame::TheirFault))?;

                prev_area = area.clone();

                let user = SubspaceId::decode(producer)
                    .await
                    .map_err(|err| err.map_other(|_| Blame::TheirFault))?;

                let signature = SubspaceSignature::decode(producer)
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

            if !decoded_cap.includes(entry) {
                return Err(DecodeError::Other(Blame::TheirFault));
            }
        };

        // This *should* be impossible (we explicitly check this at the end of the preceding `if` block, and when we don't enter that block, the decoding process itself guarantees inclusion). But better safe than sorry, this whole thing is a bit finicky and tricky after all.
        debug_assert!(decoded_cap.includes(entry));

        decoded_cap
            .into_write_capability()
            .map_err(|_| DecodeError::Other(Blame::TheirFault))
    }
}
