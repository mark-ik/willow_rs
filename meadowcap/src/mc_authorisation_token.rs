use core::marker::PhantomData;

use core::fmt;

#[cfg(feature = "dev")]
use arbitrary::Arbitrary;

use signature::{Keypair, Signer, Verifier};

use ufotofu::codec_prelude::*;
use willow_data_model::prelude::*;

use crate::WriteCapability;

/// The Willow [authorisation token](https://willowprotocol.org/specs/meadowcap/index.html#MeadowcapAuthorisationToken) provided by Meadowcap.
///
/// There are two main ways of creating these: if you yourself want to authorise an entry, you can use the [`new_for_entry`](AuthorisationToken::new_for_entry) method. If you want to verify incoming data, use the [McAuthorisationToken::new] method.
///
/// #### Examples
///
/// Authorising an entry of your own:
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
/// let cap = WriteCapability::<
///     4, 4, 4,
///     TestNamespace,
///     TestNamespaceSignature,
///     TestSubspace,
///     TestSubspaceSignature,
/// >::new_communal(Family, Alfie);
/// let ingredients = McIngredients::new(cap, AlfieSecret).unwrap();
///
/// let auth_token = McAuthorisationToken::new_for_entry(&alfies_entry, &ingredients).unwrap();
///
/// assert!(auth_token.does_authorise(&alfies_entry));
/// # }
/// ```
///
/// Verifying an untrusted entry:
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
/// let alfies_cap = WriteCapability::<
///     4, 4, 4,
///     TestNamespace,
///     TestNamespaceSignature,
///     TestSubspace,
///     TestSubspaceSignature,
/// >::new_communal(Family, Alfie);
///
/// let auth_token = McAuthorisationToken::<4, 4, 4, _, _, _, _, TestSubspaceSecret>::new(alfies_cap, AlfieSignature);
///
/// assert!(auth_token.does_authorise(&alfies_entry));
/// # }
/// ```
#[derive(Clone, PartialEq, Eq, Hash)]
pub struct McAuthorisationToken<
    const MCL: usize,
    const MCC: usize,
    const MPL: usize,
    NamespacePublicKey,
    NamespaceSignature,
    UserPublicKey,
    UserSignature,
    UserKeypair,
> {
    capability: WriteCapability<
        MCL,
        MCC,
        MPL,
        NamespacePublicKey,
        NamespaceSignature,
        UserPublicKey,
        UserSignature,
    >,
    signature: UserSignature,
    _phantom: PhantomData<UserKeypair>,
}

impl<
    const MCL: usize,
    const MCC: usize,
    const MPL: usize,
    NamespacePublicKey,
    NamespaceSignature,
    UserPublicKey,
    UserSignature,
    UserKeypair,
> fmt::Debug
    for McAuthorisationToken<
        MCL,
        MCC,
        MPL,
        NamespacePublicKey,
        NamespaceSignature,
        UserPublicKey,
        UserSignature,
        UserKeypair,
    >
where
    NamespacePublicKey: fmt::Debug,
    NamespaceSignature: fmt::Debug,
    UserPublicKey: fmt::Debug,
    UserSignature: fmt::Debug,
{
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("McAuthorisationToken")
            .field("capability", &self.capability)
            .field("signature", &self.signature)
            .finish()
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
    UserKeypair,
> Arbitrary<'a>
    for McAuthorisationToken<
        MCL,
        MCC,
        MPL,
        NamespacePublicKey,
        NamespaceSignature,
        UserPublicKey,
        UserSignature,
        UserKeypair,
    >
where
    NamespacePublicKey: Arbitrary<'a> + Verifier<NamespaceSignature> + EncodableKnownLength,
    NamespaceSignature: Arbitrary<'a> + EncodableKnownLength,
    UserPublicKey:
        Arbitrary<'a> + Clone + Verifier<UserSignature> + EncodableKnownLength + PartialEq,
    UserSignature: Arbitrary<'a> + EncodableKnownLength,
{
    fn arbitrary(u: &mut arbitrary::Unstructured<'a>) -> arbitrary::Result<Self> {
        Ok(Self::new(
            Arbitrary::arbitrary(u)?,
            Arbitrary::arbitrary(u)?,
        ))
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
    UserKeypair,
>
    McAuthorisationToken<
        MCL,
        MCC,
        MPL,
        NamespacePublicKey,
        NamespaceSignature,
        UserPublicKey,
        UserSignature,
        UserKeypair,
    >
{
    /// Manually creates a new [`McAuthorisationToken`] (as opposed to using [`AuthorisationToken::new_for_entry`](AuthorisationToken::new_for_entry)).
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
    /// let alfies_cap = WriteCapability::<
    ///     4, 4, 4,
    ///     TestNamespace,
    ///     TestNamespaceSignature,
    ///     TestSubspace,
    ///     TestSubspaceSignature,
    /// >::new_communal(Family, Alfie);
    ///
    /// let auth_token = McAuthorisationToken::<4, 4, 4, _, _, _, _, TestSubspaceSecret>::new(alfies_cap, AlfieSignature);
    ///
    /// assert!(auth_token.does_authorise(&alfies_entry));
    /// # }
    /// ```
    pub fn new(
        capability: WriteCapability<
            MCL,
            MCC,
            MPL,
            NamespacePublicKey,
            NamespaceSignature,
            UserPublicKey,
            UserSignature,
        >,
        signature: UserSignature,
    ) -> Self {
        Self {
            capability,
            signature,
            _phantom: PhantomData,
        }
    }

    /// Returns a reference to the write capability.
    pub fn capability(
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
        &self.capability
    }

    /// Returns a reference to the signature.
    pub fn signature(&self) -> &UserSignature {
        &self.signature
    }

    /// Takes ownership of the authorisation token and returns its capability and signature by value.
    pub fn into_parts(
        self,
    ) -> (
        WriteCapability<
            MCL,
            MCC,
            MPL,
            NamespacePublicKey,
            NamespaceSignature,
            UserPublicKey,
            UserSignature,
        >,
        UserSignature,
    ) {
        (self.capability, self.signature)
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
    UserKeypair,
    PD,
> AuthorisationToken<MCL, MCC, MPL, NamespacePublicKey, UserPublicKey, PD>
    for McAuthorisationToken<
        MCL,
        MCC,
        MPL,
        NamespacePublicKey,
        NamespaceSignature,
        UserPublicKey,
        UserSignature,
        UserKeypair,
    >
where
    NamespacePublicKey: Clone + PartialEq + EncodableKnownLength,
    NamespaceSignature: Clone,
    UserPublicKey: Clone + PartialEq + EncodableKnownLength + Verifier<UserSignature>,
    UserSignature: Clone,
    PD: EncodableKnownLength,
    UserKeypair: Signer<UserSignature>,
{
    type Ingredients = McIngredients<
        MCL,
        MCC,
        MPL,
        NamespacePublicKey,
        NamespaceSignature,
        UserPublicKey,
        UserSignature,
        UserKeypair,
    >;

    type CreationError = DoesNotAuthorise;

    fn new_for_entry<E>(
        entry: &E,
        ingredients: &Self::Ingredients,
    ) -> Result<Self, Self::CreationError>
    where
        E: EntrylikeExt<MCL, MCC, MPL, NamespacePublicKey, UserPublicKey, PD> + ?Sized,
    {
        if ingredients.cap.includes(entry) {
            let mut encoded_entry = Vec::with_capacity(entry.wdm_length_of_entry_encoding());
            pollster::block_on(async {
                entry
                    .wdm_encode_entry(&mut (&mut encoded_entry).into_consumer())
                    .await
                    .unwrap();
            });

            let signature = ingredients.keypair.sign(&encoded_entry);

            Ok(Self::new(ingredients.cap.clone(), signature))
        } else {
            Err(DoesNotAuthorise)
        }
    }

    fn does_authorise<E>(&self, entry: &E) -> bool
    where
        E: EntrylikeExt<MCL, MCC, MPL, NamespacePublicKey, UserPublicKey, PD> + ?Sized,
    {
        if self.capability.includes(entry) {
            let mut encoded_entry = Vec::with_capacity(entry.wdm_length_of_entry_encoding());
            pollster::block_on(async {
                entry
                    .wdm_encode_entry(&mut (&mut encoded_entry).into_consumer())
                    .await
                    .unwrap();
            });

            let verifier: &UserPublicKey = self.capability.receiver();

            matches!(verifier.verify(&encoded_entry, &self.signature), Ok(()))
        } else {
            false
        }
    }
}

/// Everything you need to authorise entries via Meadowcap: a [`WriteCapability`], and the keypair of its receiver.
#[derive(Clone, PartialEq, Eq, Hash, Debug)]
pub struct McIngredients<
    const MCL: usize,
    const MCC: usize,
    const MPL: usize,
    NamespacePublicKey,
    NamespaceSignature,
    UserPublicKey,
    UserSignature,
    UserKeypair,
> {
    cap: WriteCapability<
        MCL,
        MCC,
        MPL,
        NamespacePublicKey,
        NamespaceSignature,
        UserPublicKey,
        UserSignature,
    >,
    keypair: UserKeypair,
}

impl<
    const MCL: usize,
    const MCC: usize,
    const MPL: usize,
    NamespacePublicKey,
    NamespaceSignature,
    UserPublicKey,
    UserSignature,
    UserKeypair,
>
    McIngredients<
        MCL,
        MCC,
        MPL,
        NamespacePublicKey,
        NamespaceSignature,
        UserPublicKey,
        UserSignature,
        UserKeypair,
    >
{
    /// Returns a reference to the write capability.
    pub fn capability(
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
        &self.cap
    }

    /// Returns a reference to the keypair.
    pub fn keypair(&self) -> &UserKeypair {
        &self.keypair
    }

    /// Takes ownership of the ingredients and returns the capability and keypair by value.
    pub fn into_parts(
        self,
    ) -> (
        WriteCapability<
            MCL,
            MCC,
            MPL,
            NamespacePublicKey,
            NamespaceSignature,
            UserPublicKey,
            UserSignature,
        >,
        UserKeypair,
    ) {
        (self.cap, self.keypair)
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
    UserKeypair,
>
    McIngredients<
        MCL,
        MCC,
        MPL,
        NamespacePublicKey,
        NamespaceSignature,
        UserPublicKey,
        UserSignature,
        UserKeypair,
    >
where
    UserPublicKey: PartialEq,
    UserKeypair: Keypair<VerifyingKey = UserPublicKey>,
{
    /// Creates new [`McIngredients`], returning `None` if the keypair does not match the receiver of the capability.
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
    /// assert!(McIngredients::new(cap.clone(), AlfieSecret).is_some());
    /// assert!(McIngredients::new(cap, BettySecret).is_none());
    /// # }
    /// ```
    pub fn new(
        capability: WriteCapability<
            MCL,
            MCC,
            MPL,
            NamespacePublicKey,
            NamespaceSignature,
            UserPublicKey,
            UserSignature,
        >,
        keypair: UserKeypair,
    ) -> Option<Self> {
        if &keypair.verifying_key() == capability.receiver() {
            Some(Self {
                cap: capability,
                keypair,
            })
        } else {
            None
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
    UserKeypair,
> Arbitrary<'a>
    for McIngredients<
        MCL,
        MCC,
        MPL,
        NamespacePublicKey,
        NamespaceSignature,
        UserPublicKey,
        UserSignature,
        UserKeypair,
    >
where
    NamespacePublicKey: Arbitrary<'a> + Verifier<NamespaceSignature> + EncodableKnownLength,
    NamespaceSignature: Arbitrary<'a> + EncodableKnownLength,
    UserPublicKey:
        Arbitrary<'a> + Clone + Verifier<UserSignature> + EncodableKnownLength + PartialEq,
    UserSignature: Arbitrary<'a> + EncodableKnownLength,
    UserKeypair: Arbitrary<'a> + Keypair<VerifyingKey = UserPublicKey>,
{
    fn arbitrary(u: &mut arbitrary::Unstructured<'a>) -> arbitrary::Result<Self> {
        match Self::new(Arbitrary::arbitrary(u)?, Arbitrary::arbitrary(u)?) {
            Some(yay) => Ok(yay),
            None => Err(arbitrary::Error::IncorrectFormat),
        }
    }
}

/// An error indicating that a [`McAuthorisationToken`] does not grant write permission for some given entry.
#[derive(Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
#[cfg_attr(feature = "dev", derive(Arbitrary))]
pub struct DoesNotAuthorise;

impl core::fmt::Display for DoesNotAuthorise {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("An entry was paired with an invalid AuthorisationToken.")
    }
}

impl core::error::Error for DoesNotAuthorise {}

/// A pair of a prior [`AuthorisedEntry`] and [`Entry`], used to encoded and decode [`McAuthorisationToken`]s privately.
#[derive(PartialEq, Clone, Debug)]
pub struct PriorAuthedEntryEntryPair<
    const MCL: usize,
    const MCC: usize,
    const MPL: usize,
    NamespacePublicKey,
    NamespaceSignature,
    UserPublicKey,
    UserSignature,
    PayloadDigest,
    UserKeypair,
> {
    /// The previous [`AuthorisedEntry`] which was decoded.
    prior_authed_entry: AuthorisedEntry<
        MCL,
        MCC,
        MPL,
        NamespacePublicKey,
        UserPublicKey,
        PayloadDigest,
        McAuthorisationToken<
            MCL,
            MCC,
            MPL,
            NamespacePublicKey,
            NamespaceSignature,
            UserPublicKey,
            UserSignature,
            UserKeypair,
        >,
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
    UserKeypair,
>
    PriorAuthedEntryEntryPair<
        MCL,
        MCC,
        MPL,
        NamespacePublicKey,
        NamespaceSignature,
        UserPublicKey,
        UserSignature,
        PayloadDigest,
        UserKeypair,
    >
{
    /// Returns a new [`PriorAuthedEntryEntryPair`] with the given `prior_authed_entry` and `entry`.
    pub fn new(
        prior_authed_entry: AuthorisedEntry<
            MCL,
            MCC,
            MPL,
            NamespacePublicKey,
            UserPublicKey,
            PayloadDigest,
            McAuthorisationToken<
                MCL,
                MCC,
                MPL,
                NamespacePublicKey,
                NamespaceSignature,
                UserPublicKey,
                UserSignature,
                UserKeypair,
            >,
        >,
        entry: Entry<MCL, MCC, MPL, NamespacePublicKey, UserPublicKey, PayloadDigest>,
    ) -> Self {
        Self {
            prior_authed_entry,
            entry,
        }
    }

    /// Returns the previous [`AuthorisedEntry`] which was decoded against.
    pub fn prior_authed_entry(
        &self,
    ) -> &AuthorisedEntry<
        MCL,
        MCC,
        MPL,
        NamespacePublicKey,
        UserPublicKey,
        PayloadDigest,
        McAuthorisationToken<
            MCL,
            MCC,
            MPL,
            NamespacePublicKey,
            NamespaceSignature,
            UserPublicKey,
            UserSignature,
            UserKeypair,
        >,
    > {
        &self.prior_authed_entry
    }

    /// Returns the entry included by the [`WriteCapability`] being privately encoded against.
    pub fn entry(&self) -> &Entry<MCL, MCC, MPL, NamespacePublicKey, UserPublicKey, PayloadDigest> {
        &self.entry
    }
}

#[cfg(feature= "dev")]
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
    UserKeypair,
> Arbitrary<'a>
    for PriorAuthedEntryEntryPair<
        MCL,
        MCC,
        MPL,
        NamespacePublicKey,
        NamespaceSignature,
        UserPublicKey,
        UserSignature,
        PayloadDigest,
        UserKeypair,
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
        let prior_authed_entry: AuthorisedEntry<
            MCL,
            MCC,
            MPL,
            NamespacePublicKey,
            UserPublicKey,
            PayloadDigest,
            McAuthorisationToken<
                MCL,
                MCC,
                MPL,
                NamespacePublicKey,
                NamespaceSignature,
                UserPublicKey,
                UserSignature,
                UserKeypair,
            >,
        > = Arbitrary::arbitrary(u)?;

        let entry: Entry<MCL, MCC, MPL, NamespacePublicKey, UserPublicKey, PayloadDigest> =
            Arbitrary::arbitrary(u)?;

        Ok(Self {
            prior_authed_entry,
            entry,
        })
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
    UserKeypair,
    PayloadDigest,
>
    RelativeEncodable<
        PriorAuthedEntryEntryPair<
            MCL,
            MCC,
            MPL,
            NamespacePublicKey,
            NamespaceSignature,
            UserPublicKey,
            UserSignature,
            PayloadDigest,
            UserKeypair,
        >,
    >
    for McAuthorisationToken<
        MCL,
        MCC,
        MPL,
        NamespacePublicKey,
        NamespaceSignature,
        UserPublicKey,
        UserSignature,
        UserKeypair,
    >
where
    NamespacePublicKey: PartialEq + Clone,
    NamespaceSignature: Encodable + Clone + PartialEq,
    UserPublicKey: PartialEq + Clone + Encodable,
    UserSignature: PartialEq + Encodable + Clone,
    PayloadDigest: Clone,
{
    async fn relative_encode<C>(
        &self,
        rel: &PriorAuthedEntryEntryPair<
            MCL,
            MCC,
            MPL,
            NamespacePublicKey,
            NamespaceSignature,
            UserPublicKey,
            UserSignature,
            PayloadDigest,
            UserKeypair,
        >,
        consumer: &mut C,
    ) -> Result<(), C::Error>
    where
        C: BulkConsumer<Item = u8> + ?Sized,
    {
        let prev = &rel.prior_authed_entry;
        let entry = &rel.entry;

        let pair = crate::PriorCapEntryPair::new(
            prev.authorisation_token().capability().clone(),
            entry.clone(),
        );

        self.capability.relative_encode(&pair, consumer).await?;
        self.signature().encode(consumer).await?;

        Ok(())
    }

    /// Returns false if the relative entry's namespace is not `self`'s [granted area](https://willowprotocol.org/specs/meadowcap/index.html#communal_cap_granted_namespace), or if the relative entry is not included by `self`'s [granted area](https://willowprotocol.org/specs/meadowcap/index.html#communal_cap_granted_area).
    fn can_be_encoded_relative_to(
        &self,
        rel: &PriorAuthedEntryEntryPair<
            MCL,
            MCC,
            MPL,
            NamespacePublicKey,
            NamespaceSignature,
            UserPublicKey,
            UserSignature,
            PayloadDigest,
            UserKeypair,
        >,
    ) -> bool {
        self.capability().granted_namespace() == rel.entry.wdm_namespace_id()
            && self.capability().granted_area().wdm_includes(&rel.entry)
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
    UserKeypair,
    PayloadDigest,
>
    RelativeDecodable<
        PriorAuthedEntryEntryPair<
            MCL,
            MCC,
            MPL,
            NamespacePublicKey,
            NamespaceSignature,
            UserPublicKey,
            UserSignature,
            PayloadDigest,
            UserKeypair,
        >,
    >
    for McAuthorisationToken<
        MCL,
        MCC,
        MPL,
        NamespacePublicKey,
        NamespaceSignature,
        UserPublicKey,
        UserSignature,
        UserKeypair,
    >
where
    NamespacePublicKey: Clone + EncodableKnownLength + Verifier<NamespaceSignature> + PartialEq,
    NamespaceSignature: Decodable + EncodableKnownLength + Clone,
    UserPublicKey: PartialEq + Decodable + Clone + EncodableKnownLength + Verifier<UserSignature>,
    UserSignature: Clone + Decodable + EncodableKnownLength,
    PayloadDigest: Clone,
{
    type ErrorReason = Blame;

    async fn relative_decode<P>(
        rel: &PriorAuthedEntryEntryPair<
            MCL,
            MCC,
            MPL,
            NamespacePublicKey,
            NamespaceSignature,
            UserPublicKey,
            UserSignature,
            PayloadDigest,
            UserKeypair,
        >,
        producer: &mut P,
    ) -> Result<Self, DecodeError<P::Final, P::Error, Self::ErrorReason>>
    where
        P: BulkProducer<Item = u8> + ?Sized,
        Self: Sized,
    {
        let prev = &rel.prior_authed_entry;
        let entry = &rel.entry;

        let pair = crate::PriorCapEntryPair::new(
            prev.authorisation_token().capability().clone(),
            entry.clone(),
        );

        let write_cap = WriteCapability::relative_decode(&pair, producer).await?;
        let signature = UserSignature::decode(producer)
            .await
            .map_err(|_| DecodeError::Other(Blame::TheirFault))?;

        Ok(Self::new(write_cap, signature))
    }
}
