use core::cmp::Ordering;
use core::hash::Hash;

#[cfg(feature = "dev")]
use arbitrary::Arbitrary;

use compact_u64::*;
use order_theory::{PredecessorExceptForLeast, SuccessorExceptForGreatest};
use ufotofu::codec_prelude::*;

use willow_data_model::prelude::*;

mod possibly_valid_write_capability;
pub use possibly_valid_write_capability::*;

/// The [access mode](https://willowprotocol.org/specs/meadowcap/index.html#cap_mode) of a capability.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
#[cfg_attr(feature = "dev", derive(Arbitrary))]
pub enum AccessMode {
    /// The access mode of capabilities that grant *read* access.
    Read,
    /// The access mode of capabilities that grant *write* access.
    Write,
}

/// The information in a [communal capability](https://willowprotocol.org/specs/meadowcap/index.html#CommunalCapability) except for its [delegations](https://willowprotocol.org/specs/meadowcap/index.html#communal_cap_delegations).
#[derive(Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
#[cfg_attr(feature = "dev", derive(Arbitrary))]
pub struct CommunalGenesis<NamespacePublicKey, UserPublicKey> {
    /// The [access_mode](https://willowprotocol.org/specs/meadowcap/index.html#communal_cap_access_mode) of the capability.
    pub access_mode: AccessMode,
    /// The [namespace_key](https://willowprotocol.org/specs/meadowcap/index.html#communal_cap_namespace) of the capability.
    pub namespace_key: NamespacePublicKey,
    /// The [user_key](https://willowprotocol.org/specs/meadowcap/index.html#communal_cap_user) of the capability.
    pub user_key: UserPublicKey,
}

/// /// The information in an [owned capability](https://willowprotocol.org/specs/meadowcap/index.html#OwnedCapability) except for its [delegations](https://willowprotocol.org/specs/meadowcap/index.html#owned_cap_delegations).
#[derive(Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
#[cfg_attr(feature = "dev", derive(Arbitrary))]
pub struct OwnedGenesis<NamespacePublicKey, UserPublicKey, NamespaceSignature> {
    /// The [access_mode](https://willowprotocol.org/specs/meadowcap/index.html#owned_cap_access_mode) of the capability.
    pub access_mode: AccessMode,
    /// The [namespace_key](https://willowprotocol.org/specs/meadowcap/index.html#owned_cap_namespace) of the capability.
    pub namespace_key: NamespacePublicKey,
    /// The [user_key](https://willowprotocol.org/specs/meadowcap/index.html#owned_cap_user) of the capability.
    pub user_key: UserPublicKey,
    /// The [initial_authorisation](https://willowprotocol.org/specs/meadowcap/index.html#owned_cap_initial_authorisation) of the capability.
    pub initial_authorisation: NamespaceSignature,
}

/// The information in a capability except for its delegations.
///
/// Selling England by the pound.
#[derive(Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
#[cfg_attr(feature = "dev", derive(Arbitrary))]
pub enum Genesis<NamespacePublicKey, UserPublicKey, NamespaceSignature> {
    /// All non-[delegation](https://willowprotocol.org/specs/meadowcap/index.html#communal_cap_delegations) information of a [communal capability](https://willowprotocol.org/specs/meadowcap/index.html#CommunalCapability).
    Communal(CommunalGenesis<NamespacePublicKey, UserPublicKey>),
    /// All non-[delegation](https://willowprotocol.org/specs/meadowcap/index.html#owned_cap_delegations) information of a [communal capability](https://willowprotocol.org/specs/meadowcap/index.html#OwnedCapability).
    Owned(OwnedGenesis<NamespacePublicKey, UserPublicKey, NamespaceSignature>),
}

impl<NamespacePublicKey, UserPublicKey, NamespaceSignature>
    Genesis<NamespacePublicKey, UserPublicKey, NamespaceSignature>
{
    /// Returns the access mode of the capability.
    pub fn access_mode(&self) -> AccessMode {
        match self {
            Genesis::Communal(g) => g.access_mode,
            Genesis::Owned(g) => g.access_mode,
        }
    }

    /// Returns the namespace key of the capability.
    pub fn namespace_key(&self) -> &NamespacePublicKey {
        match self {
            Genesis::Communal(g) => &g.namespace_key,
            Genesis::Owned(g) => &g.namespace_key,
        }
    }

    /// Returns the user key of the capability.
    pub fn user_key(&self) -> &UserPublicKey {
        match self {
            Genesis::Communal(g) => &g.user_key,
            Genesis::Owned(g) => &g.user_key,
        }
    }

    /// Returns `true` if and only if this is the genesis of an owned capability.
    pub fn is_owned(&self) -> bool {
        matches!(self, Genesis::Owned(_))
    }
}

/// The information describing a single delegation of a capability.
///
/// Specification: [communal](https://willowprotocol.org/specs/meadowcap/index.html#communal_cap_delegations) and [owned](https://willowprotocol.org/specs/meadowcap/index.html#owned_cap_delegations) (both are identical data types).
#[derive(Clone, Debug)]
#[cfg_attr(feature = "dev", derive(Arbitrary))]
pub struct Delegation<
    const MCL: usize,
    const MCC: usize,
    const MPL: usize,
    UserPublicKey,
    UserSignature,
> {
    /// The area for which to bestow access rights.
    pub area: Area<MCL, MCC, MPL, UserPublicKey>,
    /// The user to whom to bestow access rights.
    pub user: UserPublicKey,
    /// A signature by the previous recipient of the capability, authorising the delegation.
    pub signature: UserSignature,
}

impl<const MCL: usize, const MCC: usize, const MPL: usize, UserPublicKey, UserSignature> PartialEq
    for Delegation<MCL, MCC, MPL, UserPublicKey, UserSignature>
where
    UserPublicKey: PartialEq,
    UserSignature: PartialEq,
{
    fn eq(&self, other: &Self) -> bool {
        self.area.nonsemantic_eq(&other.area)
            && self.user == other.user
            && self.signature == other.signature
    }
}

impl<const MCL: usize, const MCC: usize, const MPL: usize, UserPublicKey, UserSignature> Eq
    for Delegation<MCL, MCC, MPL, UserPublicKey, UserSignature>
where
    UserPublicKey: Eq,
    UserSignature: Eq,
{
}

impl<const MCL: usize, const MCC: usize, const MPL: usize, UserPublicKey, UserSignature> PartialOrd
    for Delegation<MCL, MCC, MPL, UserPublicKey, UserSignature>
where
    UserPublicKey: PartialOrd,
    UserSignature: PartialOrd,
{
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        match self.area.nonsemantic_partial_cmp(&other.area) {
            Some(Ordering::Equal) => {}
            ord => return ord,
        }
        match self.user.partial_cmp(&other.user) {
            Some(Ordering::Equal) => {}
            ord => return ord,
        }
        self.signature.partial_cmp(&other.signature)
    }
}

impl<const MCL: usize, const MCC: usize, const MPL: usize, UserPublicKey, UserSignature> Ord
    for Delegation<MCL, MCC, MPL, UserPublicKey, UserSignature>
where
    UserPublicKey: Ord,
    UserSignature: Ord,
{
    fn cmp(&self, other: &Self) -> Ordering {
        self.area.nonsemantic_cmp(&other.area).then_with(|| {
            self.user
                .cmp(&other.user)
                .then_with(|| self.signature.cmp(&other.signature))
        })
    }
}

impl<const MCL: usize, const MCC: usize, const MPL: usize, UserPublicKey, UserSignature> Hash
    for Delegation<MCL, MCC, MPL, UserPublicKey, UserSignature>
where
    UserPublicKey: Hash,
    UserSignature: Hash,
{
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.area.nonsemantic_hash(state);
        self.user.hash(state);
        self.signature.hash(state);
    }
}

/// Our internal representation of a capability that must not necessarily be valid.
#[derive(Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
#[cfg_attr(feature = "dev", derive(Arbitrary))]
pub(crate) struct RawCapability<
    const MCL: usize,
    const MCC: usize,
    const MPL: usize,
    NamespacePublicKey,
    NamespaceSignature,
    UserPublicKey,
    UserSignature,
> {
    pub genesis: Genesis<NamespacePublicKey, UserPublicKey, NamespaceSignature>,
    pub delegations: Vec<Delegation<MCL, MCC, MPL, UserPublicKey, UserSignature>>,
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
    RawCapability<
        MCL,
        MCC,
        MPL,
        NamespacePublicKey,
        NamespaceSignature,
        UserPublicKey,
        UserSignature,
    >
{
    pub fn access_mode(&self) -> AccessMode {
        self.genesis.access_mode()
    }

    pub fn receiver(&self) -> &UserPublicKey {
        match self.delegations.last() {
            None => self.genesis.user_key(),
            Some(final_delegation) => &final_delegation.user,
        }
    }

    pub fn granted_namespace(&self) -> &NamespacePublicKey {
        self.genesis.namespace_key()
    }

    /// Returns a reference to the [area to which this grants access](https://willowprotocol.org/specs/meadowcap/index.html#cap_granted_area) (assuming this capability is valid), or `None` if there is no delegation step which restricts the initial area.
    ///
    /// This method is slightly inconvenient to work with (you need special logic if there are no delegation steps), but it is efficient because it never explicitly creates a new area value. Hence, we use this this method internally whenever possible.
    pub fn granted_area_ref(&self) -> Option<&Area<MCL, MCC, MPL, UserPublicKey>> {
        match self.delegations.last() {
            None => None,
            Some(final_delegation) => Some(&final_delegation.area),
        }
    }

    /// Returns the [`Genesis`] of this capability.
    pub fn genesis(&self) -> &Genesis<NamespacePublicKey, UserPublicKey, NamespaceSignature> {
        &self.genesis
    }

    /// Returns `true` if and only if this is an owned capability.
    pub fn is_owned(&self) -> bool {
        self.genesis.is_owned()
    }

    /// Returns a slice of the [`Delegations`](Delegation) of this capability.
    pub fn delegations(&self) -> &[Delegation<MCL, MCC, MPL, UserPublicKey, UserSignature>] {
        &self.delegations
    }

    /// Creates a new [communal](https://willowprotocol.org/specs/meadowcap/index.html#communal_capabilities) capability with no delegations.
    pub fn new_communal(
        access_mode: AccessMode,
        namespace_key: NamespacePublicKey,
        user_key: UserPublicKey,
    ) -> Self {
        Self {
            genesis: Genesis::Communal(CommunalGenesis {
                access_mode,
                namespace_key,
                user_key,
            }),
            delegations: vec![],
        }
    }

    /// Creates a new [owned](https://willowprotocol.org/specs/meadowcap/index.html#owned_capabilities) capability with no delegations.
    pub fn new_owned(
        access_mode: AccessMode,
        namespace_key: NamespacePublicKey,
        user_key: UserPublicKey,
        initial_authorisation: NamespaceSignature,
    ) -> Self {
        Self {
            genesis: Genesis::Owned(OwnedGenesis {
                access_mode,
                namespace_key,
                user_key,
                initial_authorisation,
            }),
            delegations: vec![],
        }
    }

    /// Appends a new [`Delegation`] to this capability, without checking whether it is valid.
    pub fn append_delegation(
        &mut self,
        delegation: Delegation<MCL, MCC, MPL, UserPublicKey, UserSignature>,
    ) {
        self.delegations.push(delegation)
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
> RawCapability<MCL, MCC, MPL, NamespacePublicKey, NamespaceSignature, UserPublicKey, UserSignature>
where
    UserPublicKey: Clone + Ord + PredecessorExceptForLeast + SuccessorExceptForGreatest,
{
    pub fn granted_area(&self) -> Area<MCL, MCC, MPL, UserPublicKey> {
        match self.granted_area_ref() {
            Some(area) => area.clone(),
            None => match &self.genesis {
                Genesis::Communal(comcap) => Area::new_subspace(comcap.user_key.clone()),
                Genesis::Owned(_) => Area::full(),
            },
        }
    }

    /// Returns whether the given area is contained in the [granted area](PossiblyValidWriteCapability::granted_area_ref) of this capability.
    pub fn includes_area(&self, area: &Area<MCL, MCC, MPL, UserPublicKey>) -> bool {
        match self.granted_area_ref() {
            Some(area) => area.wdm_includes_grouping(area),
            None => match &self.genesis {
                Genesis::Communal(comcap) => Some(&comcap.user_key) == area.subspace(),
                Genesis::Owned(_) => true,
            },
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
> RawCapability<MCL, MCC, MPL, NamespacePublicKey, NamespaceSignature, UserPublicKey, UserSignature>
where
    UserPublicKey: Clone + Ord + PredecessorExceptForLeast + SuccessorExceptForGreatest,
    NamespacePublicKey: PartialEq,
{
    /// Returns whether the given [namespaced](Namespaced) [coordinate](Coordinatelike) is covered by this capability.
    pub fn includes<T>(&self, t: &T) -> bool
    where
        T: Namespaced<NamespacePublicKey> + Coordinatelike<MCL, MCC, MPL, UserPublicKey>,
    {
        if t.wdm_namespace_id() == self.granted_namespace() {
            match self.granted_area_ref() {
                Some(area) => area.wdm_includes(t),
                None => match &self.genesis {
                    Genesis::Communal(comcap) => &comcap.user_key == t.wdm_subspace_id(),
                    Genesis::Owned(_) => true,
                },
            }
        } else {
            false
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
    RawCapability<
        MCL,
        MCC,
        MPL,
        NamespacePublicKey,
        NamespaceSignature,
        UserPublicKey,
        UserSignature,
    >
{
    pub fn is_valid(&self) -> bool {
        todo!()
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
    for RawCapability<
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
    UserPublicKey: Encodable,
    UserSignature: Encodable,
{
    async fn encode<C>(&self, consumer: &mut C) -> Result<(), C::Error>
    where
        C: BulkConsumer<Item = u8> + ?Sized,
    {
        let mut header = 0u8;

        if self.is_owned() {
            header |= 0b1000_0000;
        }
        if self.access_mode() == AccessMode::Write {
            header |= 0b0100_0000;
        }

        let delegations_length = self.delegations.len() as u64;
        write_tag(&mut header, 6, 2, delegations_length);

        consumer.consume_item(header).await?;

        todo!();

        // let prev_area = match self.genesis() {
        //     Genesis::Communal(CommunalGenesis {
        //         namespace_key,
        //         user_key,
        //         ..
        //     }) => {
        //         consumer.consume_encoded(namespace_key).await?;
        //         consumer.consume_encoded(user_key).await?;

        //         Area::new_subspace(user_key)
        //     }
        //     Genesis::Owned(OwnedGenesis {
        //         namespace_key,
        //         user_key,
        //         initial_authorisation,
        //         ..
        //     }) => {
        //         consumer.consume_encoded(namespace_key).await?;
        //         consumer.consume_encoded(user_key).await?;
        //         consumer.consume_encoded(initial_authorisation).await?;

        //         Area::full()
        //     }
        // };

        // cu64_encode(delegations_length, 6, consumer).await?;

        // for delegation in self.delegations.iter() {
        //     todo!("are in area");
        //     consumer.consume_encoded(&delegation.user).await?;
        //     consumer.consume_encoded(&delegation.signature).await?;
        // }

        Ok(())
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
    for RawCapability<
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
    UserPublicKey: EncodableKnownLength,
    UserSignature: EncodableKnownLength,
{
    fn len_of_encoding(&self) -> usize {
        todo!()
    }
}

/// Implements decoding according to the [EncodeMcCapability](https://willowprotocol.org/specs/encodings/index.html#EncodeMcCapability) encoding relation. **Does not check the validity** of the decoded capability.
impl<
    const MCL: usize,
    const MCC: usize,
    const MPL: usize,
    NamespacePublicKey,
    NamespaceSignature,
    UserPublicKey,
    UserSignature,
> Decodable
    for RawCapability<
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

    // Required method
    async fn decode<P>(
        producer: &mut P,
    ) -> Result<Self, DecodeError<P::Final, P::Error, Self::ErrorReason>>
    where
        P: BulkProducer<Item = u8> + ?Sized,
        Self: Sized,
    {
        todo!()
    }
}

/// Implements decoding according to the [encode_mc_capability](https://willowprotocol.org/specs/encodings/index.html#encode_mc_capability) encoding function. **Does not check the validity** of the decoded capability.
impl<
    const MCL: usize,
    const MCC: usize,
    const MPL: usize,
    NamespacePublicKey,
    NamespaceSignature,
    UserPublicKey,
    UserSignature,
> DecodableCanonic
    for RawCapability<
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
        todo!()
    }
}
