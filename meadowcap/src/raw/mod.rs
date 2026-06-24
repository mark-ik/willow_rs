//! Lower-level details of Meadowcap.
//!
//! In particular, this module allows working with capabilities that are not guaranteed to be [valid](https://willowprotocol.org/specs/meadowcap/index.html#cap_valid).
use core::hash::Hash;

use derive_more::{Display, Error};
use signature::Verifier;

#[cfg(feature = "dev")]
use arbitrary::Arbitrary;

use compact_u64::*;
use ufotofu::codec_prelude::*;

use willow_data_model::prelude::*;

#[cfg(feature = "dev")]
use willow_data_model::groupings::arbitrary_area_in_area;

mod possibly_valid_write_capability;
pub use possibly_valid_write_capability::*;

mod possibly_valid_read_capability;
pub use possibly_valid_read_capability::*;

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

/// The information in an [owned capability](https://willowprotocol.org/specs/meadowcap/index.html#OwnedCapability) except for its [delegations](https://willowprotocol.org/specs/meadowcap/index.html#owned_cap_delegations).
#[derive(Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
#[cfg_attr(feature = "dev", derive(Arbitrary))]
pub struct OwnedGenesis<NamespacePublicKey, NamespaceSignature, UserPublicKey> {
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
pub enum Genesis<NamespacePublicKey, NamespaceSignature, UserPublicKey> {
    /// All non-[delegation](https://willowprotocol.org/specs/meadowcap/index.html#communal_cap_delegations) information of a [communal capability](https://willowprotocol.org/specs/meadowcap/index.html#CommunalCapability).
    Communal(CommunalGenesis<NamespacePublicKey, UserPublicKey>),
    /// All non-[delegation](https://willowprotocol.org/specs/meadowcap/index.html#owned_cap_delegations) information of a [communal capability](https://willowprotocol.org/specs/meadowcap/index.html#OwnedCapability).
    Owned(OwnedGenesis<NamespacePublicKey, NamespaceSignature, UserPublicKey>),
}

impl<NamespacePublicKey, NamespaceSignature, UserPublicKey>
    Genesis<NamespacePublicKey, NamespaceSignature, UserPublicKey>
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

impl<NamespacePublicKey, NamespaceSignature, UserPublicKey>
    Genesis<NamespacePublicKey, NamespaceSignature, UserPublicKey>
where
    UserPublicKey: Clone,
{
    fn granted_area<const MCL: usize, const MCC: usize, const MPL: usize>(
        &self,
    ) -> Area<MCL, MCC, MPL, UserPublicKey> {
        match self {
            Genesis::Communal(comcap) => Area::new_subspace_area(comcap.user_key.clone()),
            Genesis::Owned(_) => Area::full(),
        }
    }
}

impl<NamespacePublicKey, NamespaceSignature, UserPublicKey>
    Genesis<NamespacePublicKey, NamespaceSignature, UserPublicKey>
where
    UserPublicKey: PartialEq,
{
    /// Returns whether the given area is contained in the [granted area](PossiblyValidWriteCapability::granted_area_ref) of this genesis.
    pub fn includes_area<const MCL: usize, const MCC: usize, const MPL: usize>(
        &self,
        area: &Area<MCL, MCC, MPL, UserPublicKey>,
    ) -> bool {
        match &self {
            Genesis::Communal(comcap) => Some(&comcap.user_key) == area.subspace(),
            Genesis::Owned(_) => true,
        }
    }
}

impl<NamespacePublicKey, NamespaceSignature, UserPublicKey>
    Genesis<NamespacePublicKey, NamespaceSignature, UserPublicKey>
where
    NamespacePublicKey: Verifier<NamespaceSignature>,
    UserPublicKey: EncodableKnownLength,
{
    /// Returns whether this genesis is valid.
    pub fn is_valid(&self) -> bool {
        match self {
            Genesis::Communal(_) => true,
            Genesis::Owned(OwnedGenesis {
                access_mode,
                namespace_key,
                user_key,
                initial_authorisation,
            }) => {
                let data_to_sign = owned_genesis_data_to_sign(*access_mode, user_key);

                namespace_key
                    .verify(&data_to_sign[..], initial_authorisation)
                    .is_ok()
            }
        }
    }
}

pub(crate) fn owned_genesis_data_to_sign<UserPublicKey>(
    access_mode: AccessMode,
    user_key: UserPublicKey,
) -> Box<[u8]>
where
    UserPublicKey: EncodableKnownLength,
{
    let mut data_to_sign = vec![0; 1 + user_key.len_of_encoding()];
    data_to_sign[0] = if access_mode == AccessMode::Read {
        2
    } else {
        3
    };

    pollster::block_on(async {
        user_key.encode(&mut (&mut data_to_sign[1..]).into_consumer()).await
                        .expect("`user_key.len_of_encoding()` should have been accurate, so the slice should have been sufficiently large");
    });

    data_to_sign.into_boxed_slice()
}

/// The information describing a single delegation of a capability.
///
/// Specification: [communal](https://willowprotocol.org/specs/meadowcap/index.html#communal_cap_delegations) and [owned](https://willowprotocol.org/specs/meadowcap/index.html#owned_cap_delegations) (both are identical data types).
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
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

/// An error indicating that an operation would create an invalid capability.
#[derive(Clone, Display, Error, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
#[display("operation would create invalid capability")]
#[cfg_attr(feature = "dev", derive(Arbitrary))]
pub struct InvalidCapability;

/// Our internal representation of a capability that must not necessarily be valid.
///
/// This type *does* enforce that each delegation is contained in the prior granted area.
#[derive(Clone, PartialEq, Eq, Hash, Debug)]
pub(crate) struct RawCapability<
    const MCL: usize,
    const MCC: usize,
    const MPL: usize,
    NamespacePublicKey,
    NamespaceSignature,
    UserPublicKey,
    UserSignature,
> {
    pub genesis: Genesis<NamespacePublicKey, NamespaceSignature, UserPublicKey>,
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
    pub fn genesis(&self) -> &Genesis<NamespacePublicKey, NamespaceSignature, UserPublicKey> {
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
    UserPublicKey: PartialEq,
{
    /// Returns whether the given area is contained in the [granted area](PossiblyValidWriteCapability::granted_area_ref) of this capability.
    pub fn includes_area(&self, area: &Area<MCL, MCC, MPL, UserPublicKey>) -> bool {
        match self.granted_area_ref() {
            Some(granted_area) => granted_area.wdm_includes_grouping(area),
            None => self.genesis.includes_area(area),
        }
    }

    /// Appends a new [`Delegation`] to this capability, returning an error if the resulting granted area would not be included in the previous granted area. **Does not verify any signatures.**
    pub fn try_append_delegation(
        &mut self,
        delegation: Delegation<MCL, MCC, MPL, UserPublicKey, UserSignature>,
    ) -> Result<(), InvalidCapability> {
        if self.includes_area(&delegation.area) {
            self.delegations.push(delegation);
            Ok(())
        } else {
            Err(InvalidCapability)
        }
    }

    /// Appends a new [`Delegation`] to this capability, panicking if the resulting granted area would not be included in the previous granted area. **Does not verify any signatures.**
    pub fn append_delegation(
        &mut self,
        delegation: Delegation<MCL, MCC, MPL, UserPublicKey, UserSignature>,
    ) {
        self.try_append_delegation(delegation).unwrap()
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
    UserPublicKey: Clone,
{
    pub fn granted_area(&self) -> Area<MCL, MCC, MPL, UserPublicKey> {
        match self.granted_area_ref() {
            Some(area) => area.clone(),
            None => self.genesis.granted_area(),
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
    UserPublicKey: PartialEq,
    NamespacePublicKey: PartialEq,
{
    /// Returns whether the given [namespaced](Namespaced) [coordinate](Coordinatelike) is covered by this capability.
    pub fn includes<T>(&self, t: &T) -> bool
    where
        T: Namespaced<NamespacePublicKey> + Coordinatelike<MCL, MCC, MPL, UserPublicKey> + ?Sized,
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
> RawCapability<MCL, MCC, MPL, NamespacePublicKey, NamespaceSignature, UserPublicKey, UserSignature>
where
    NamespacePublicKey: Verifier<NamespaceSignature> + EncodableKnownLength,
    NamespaceSignature: EncodableKnownLength,
    UserPublicKey: Verifier<UserSignature> + EncodableKnownLength + PartialEq,
    UserSignature: EncodableKnownLength,
{
    pub fn is_valid(&self) -> bool {
        if !self.genesis.is_valid() {
            return false;
        }

        match self.delegations.first() {
            None => true,
            Some(first_delegation) => {
                if !self.genesis.includes_area(&first_delegation.area) {
                    return false;
                }

                match self.validate_first_delegation(first_delegation) {
                    Err(InvalidCapability) => false,
                    Ok((mut prev_area, mut prev_signature, mut prev_receiver)) => {
                        for delegation in self.delegations[1..].iter() {
                            if !prev_area.wdm_includes_grouping(&delegation.area.as_ref_subspace())
                            {
                                return false;
                            }

                            match Self::validate_non_first_delegation(
                                delegation,
                                &prev_area,
                                prev_signature,
                                prev_receiver,
                            ) {
                                Ok((new_area, new_signature, new_receiver)) => {
                                    prev_area = new_area;
                                    prev_signature = new_signature;
                                    prev_receiver = new_receiver;
                                }
                                Err(InvalidCapability) => {
                                    return false;
                                }
                            }
                        }

                        true
                    }
                }
            }
        }
    }

    /// When calling this on a valid capability and this returns Ok(()), self is guaranteed to stay valid.
    pub fn try_append_delegation_checking_validity(
        &mut self,
        new_delegation: Delegation<MCL, MCC, MPL, UserPublicKey, UserSignature>,
    ) -> Result<(), InvalidCapability> {
        if self.includes_area(&new_delegation.area) {
            match self.delegations.last() {
                None => {
                    self.validate_first_delegation(&new_delegation)?;
                }
                Some(prev_delegation) => {
                    Self::validate_non_first_delegation(
                        &new_delegation,
                        &prev_delegation.area.as_ref_subspace(),
                        &prev_delegation.signature,
                        &prev_delegation.user,
                    )?;
                }
            }

            self.delegations.push(new_delegation);
            Ok(())
        } else {
            Err(InvalidCapability)
        }
    }

    pub(crate) fn create_handover(
        &self,
        new_area: &Area<MCL, MCC, MPL, UserPublicKey>,
        new_receiver: &UserPublicKey,
        last_delegation: Option<&Delegation<MCL, MCC, MPL, UserPublicKey, UserSignature>>,
    ) -> Box<[u8]> {
        match last_delegation {
            None => match self.genesis() {
                Genesis::Communal(CommunalGenesis {
                    access_mode,
                    namespace_key,
                    user_key,
                }) => {
                    let initial_area = Area::new_subspace_area(user_key);

                    let delegation_area = new_area.as_ref_subspace();

                    let mut handover = vec![
                        0;
                        1 + namespace_key.len_of_encoding()
                            + delegation_area
                                .len_of_relative_encoding(&initial_area)
                            + new_receiver.len_of_encoding()
                    ];

                    handover[0] = if access_mode == &AccessMode::Read {
                        0
                    } else {
                        1
                    };

                    pollster::block_on(async {
                        let mut con = (&mut handover[1..]).into_consumer();

                        con.consume_encoded(namespace_key).await.unwrap();
                        con.consume_relative_encoded(&delegation_area, &initial_area)
                            .await
                            .unwrap();
                        con.consume_encoded(new_receiver).await.unwrap();
                    });

                    handover.into_boxed_slice()
                }
                Genesis::Owned(OwnedGenesis {
                    initial_authorisation,
                    ..
                }) => {
                    let initial_area = Area::full();

                    let mut handover = Vec::with_capacity(
                        new_area.len_of_relative_encoding(&initial_area)
                            + initial_authorisation.len_of_encoding()
                            + new_receiver.len_of_encoding(),
                    );

                    pollster::block_on(async {
                        let mut con = (&mut handover).into_consumer();

                        con.consume_relative_encoded(new_area, &initial_area)
                            .await
                            .unwrap();
                        con.consume_encoded(initial_authorisation).await.unwrap();
                        con.consume_encoded(&new_receiver).await.unwrap();
                    });

                    handover.into_boxed_slice()
                }
            },
            Some(last_delegation) => {
                let mut handover = Vec::with_capacity(
                    new_area.len_of_relative_encoding(&last_delegation.area)
                        + last_delegation.signature.len_of_encoding()
                        + new_receiver.len_of_encoding(),
                );

                pollster::block_on(async {
                    let mut con = (&mut handover).into_consumer();

                    con.consume_relative_encoded(new_area, &last_delegation.area)
                        .await
                        .unwrap();
                    con.consume_encoded(&last_delegation.signature)
                        .await
                        .unwrap();
                    con.consume_encoded(new_receiver).await.unwrap();
                });

                handover.into_boxed_slice()
            }
        }
    }

    fn validate_first_delegation<'dele>(
        &self,
        first_delegation: &'dele Delegation<MCL, MCC, MPL, UserPublicKey, UserSignature>,
    ) -> Result<
        (
            Area<MCL, MCC, MPL, &'dele UserPublicKey>,
            &'dele UserSignature,
            &'dele UserPublicKey,
        ),
        InvalidCapability,
    > {
        Ok(match self.genesis() {
            Genesis::Communal(CommunalGenesis { user_key, .. }) => {
                let handover =
                    self.create_handover(&first_delegation.area, &first_delegation.user, None);

                if user_key
                    .verify(&handover, &first_delegation.signature)
                    .is_ok()
                {
                    (
                        first_delegation.area.as_ref_subspace(),
                        &first_delegation.signature,
                        &first_delegation.user,
                    )
                } else {
                    return Err(InvalidCapability);
                }
            }
            Genesis::Owned(OwnedGenesis { user_key, .. }) => {
                let handover =
                    self.create_handover(&first_delegation.area, &first_delegation.user, None);

                if user_key
                    .verify(&handover, &first_delegation.signature)
                    .is_ok()
                {
                    (
                        first_delegation.area.as_ref_subspace(),
                        &first_delegation.signature,
                        &first_delegation.user,
                    )
                } else {
                    return Err(InvalidCapability);
                }
            }
        })
    }

    fn validate_non_first_delegation<'dele>(
        delegation: &'dele Delegation<MCL, MCC, MPL, UserPublicKey, UserSignature>,
        prev_area: &Area<MCL, MCC, MPL, &'dele UserPublicKey>,
        prev_signature: &'dele UserSignature,
        prev_receiver: &'dele UserPublicKey,
    ) -> Result<
        (
            Area<MCL, MCC, MPL, &'dele UserPublicKey>,
            &'dele UserSignature,
            &'dele UserPublicKey,
        ),
        InvalidCapability,
    > {
        let current_area = delegation.area.as_ref_subspace();

        let mut handover = Vec::with_capacity(
            current_area.len_of_relative_encoding(prev_area)
                + prev_signature.len_of_encoding()
                + delegation.user.len_of_encoding(),
        );

        pollster::block_on(async {
            let mut con = (&mut handover).into_consumer();

            con.consume_relative_encoded(&current_area, prev_area)
                .await
                .unwrap();
            con.consume_encoded(prev_signature).await.unwrap();
            con.consume_encoded(&delegation.user).await.unwrap();
        });

        if prev_receiver
            .verify(&handover, &delegation.signature)
            .is_ok()
        {
            Ok((current_area, &delegation.signature, &delegation.user))
        } else {
            Err(InvalidCapability)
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
    UserPublicKey: Encodable + PartialEq + Clone,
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

        let mut prev_area = match self.genesis() {
            Genesis::Communal(CommunalGenesis {
                namespace_key,
                user_key,
                ..
            }) => {
                consumer.consume_encoded(namespace_key).await?;
                consumer.consume_encoded(user_key).await?;

                Area::new_subspace_area(user_key)
            }
            Genesis::Owned(OwnedGenesis {
                namespace_key,
                user_key,
                initial_authorisation,
                ..
            }) => {
                consumer.consume_encoded(namespace_key).await?;
                consumer.consume_encoded(user_key).await?;
                consumer.consume_encoded(initial_authorisation).await?;

                Area::full()
            }
        };

        cu64_encode(delegations_length, 6, consumer).await?;

        let mut current_area;

        for delegation in self.delegations.iter() {
            current_area = delegation.area.as_ref_subspace();

            consumer
                .consume_relative_encoded(&current_area, &prev_area)
                .await?;
            consumer.consume_encoded(&delegation.user).await?;
            consumer.consume_encoded(&delegation.signature).await?;

            prev_area = current_area;
        }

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
    UserPublicKey: EncodableKnownLength + PartialEq + Clone,
    UserSignature: EncodableKnownLength,
{
    fn len_of_encoding(&self) -> usize {
        let mut len = 1; // header byte

        let mut prev_area = match self.genesis() {
            Genesis::Communal(CommunalGenesis {
                namespace_key,
                user_key,
                ..
            }) => {
                len += namespace_key.len_of_encoding();
                len += user_key.len_of_encoding();

                Area::new_subspace_area(user_key)
            }
            Genesis::Owned(OwnedGenesis {
                namespace_key,
                user_key,
                initial_authorisation,
                ..
            }) => {
                len += namespace_key.len_of_encoding();
                len += user_key.len_of_encoding();
                len += initial_authorisation.len_of_encoding();

                Area::full()
            }
        };

        len += cu64_len_of_encoding(6, self.delegations.len() as u64);

        let mut current_area;

        for delegation in self.delegations.iter() {
            current_area = delegation.area.as_ref_subspace();

            len += current_area.len_of_relative_encoding(&prev_area);
            len += delegation.user.len_of_encoding();
            len += delegation.signature.len_of_encoding();

            prev_area = current_area;
        }

        len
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
where
    NamespacePublicKey: DecodableCanonic<ErrorCanonic: Into<Blame>>,
    NamespaceSignature: DecodableCanonic<ErrorCanonic: Into<Blame>>,
    UserPublicKey:
        DecodableCanonic<ErrorReason: Into<Blame>, ErrorCanonic: Into<Blame>> + Clone + PartialEq,
    UserSignature: DecodableCanonic<ErrorCanonic: Into<Blame>>,
{
    type ErrorReason = Blame;

    async fn decode<P>(
        producer: &mut P,
    ) -> Result<Self, DecodeError<P::Final, P::Error, Self::ErrorReason>>
    where
        P: BulkProducer<Item = u8> + ?Sized,
        Self: Sized,
    {
        let header = producer.produce_item().await?;

        let owned = header & 0b1000_0000 > 0;

        let access_mode = if header & 0b0100_0000 > 0 {
            AccessMode::Write
        } else {
            AccessMode::Read
        };

        let namespace_key = producer
            .produce_decoded_canonic()
            .await
            .map_err(|err| err.map_other(Into::into))?;
        let user_key: UserPublicKey = producer
            .produce_decoded_canonic()
            .await
            .map_err(|err| err.map_other(Into::into))?;

        let (genesis, initial_area) = if owned {
            (
                Genesis::Owned(OwnedGenesis {
                    access_mode,
                    namespace_key,
                    user_key,
                    initial_authorisation: producer
                        .produce_decoded_canonic()
                        .await
                        .map_err(|err| err.map_other(Into::into))?,
                }),
                Area::full(),
            )
        } else {
            (
                Genesis::Communal(CommunalGenesis {
                    access_mode,
                    namespace_key,
                    user_key: user_key.clone(),
                }),
                Area::new_subspace_area(user_key),
            )
        };

        let delegations_length = cu64_decode(header, 6, 2, producer)
            .await
            .map_err(|err| err.map_other(|_| Blame::TheirFault))?;

        let mut delegations = Vec::new();

        for _ in 0..usize::try_from(delegations_length)
            .map_err(|_| DecodeError::Other(Blame::OurFault))?
        {
            let area = producer
                .produce_relative_decoded(
                    delegations
                        .last()
                        .map(|del_ref: &Delegation<MCL, MCC, MPL, _, _>| &del_ref.area)
                        .unwrap_or(&initial_area),
                )
                .await?;
            let user = producer
                .produce_decoded_canonic()
                .await
                .map_err(|err| err.map_other(Into::into))?;
            let signature = producer
                .produce_decoded_canonic()
                .await
                .map_err(|err| err.map_other(Into::into))?;

            delegations.push(Delegation {
                area,
                user,
                signature,
            });
        }

        Ok(Self {
            genesis,
            delegations,
        })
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
where
    NamespacePublicKey: DecodableCanonic<ErrorCanonic: Into<Blame>>,
    NamespaceSignature: DecodableCanonic<ErrorCanonic: Into<Blame>>,
    UserPublicKey:
        DecodableCanonic<ErrorReason: Into<Blame>, ErrorCanonic: Into<Blame>> + Clone + PartialEq,
    UserSignature: DecodableCanonic<ErrorCanonic: Into<Blame>>,
{
    type ErrorCanonic = Blame;

    async fn decode_canonic<P>(
        producer: &mut P,
    ) -> Result<Self, DecodeError<P::Final, P::Error, Self::ErrorCanonic>>
    where
        P: BulkProducer<Item = u8> + ?Sized,
        Self: Sized,
    {
        let header = producer.produce_item().await?;

        let owned = header & 0b1000_0000 > 0;

        let access_mode = if header & 0b0100_0000 > 0 {
            AccessMode::Write
        } else {
            AccessMode::Read
        };

        let namespace_key = producer
            .produce_decoded_canonic()
            .await
            .map_err(|err| err.map_other(Into::into))?;
        let user_key: UserPublicKey = producer
            .produce_decoded_canonic()
            .await
            .map_err(|err| err.map_other(Into::into))?;

        let (genesis, initial_area) = if owned {
            (
                Genesis::Owned(OwnedGenesis {
                    access_mode,
                    namespace_key,
                    user_key,
                    initial_authorisation: producer
                        .produce_decoded_canonic()
                        .await
                        .map_err(|err| err.map_other(Into::into))?,
                }),
                Area::full(),
            )
        } else {
            (
                Genesis::Communal(CommunalGenesis {
                    access_mode,
                    namespace_key,
                    user_key: user_key.clone(),
                }),
                Area::new_subspace_area(user_key),
            )
        };

        let delegations_length = cu64_decode_canonic(header, 6, 2, producer)
            .await
            .map_err(|err| err.map_other(|_| Blame::TheirFault))?;

        let mut delegations = Vec::new();

        for _ in 0..usize::try_from(delegations_length)
            .map_err(|_| DecodeError::Other(Blame::OurFault))?
        {
            let area = producer
                .produce_relative_decoded_canonic(
                    delegations
                        .last()
                        .map(|del_ref: &Delegation<MCL, MCC, MPL, _, _>| &del_ref.area)
                        .unwrap_or(&initial_area),
                )
                .await?;
            let user = producer
                .produce_decoded_canonic()
                .await
                .map_err(|err| err.map_other(Into::into))?;
            let signature = producer
                .produce_decoded_canonic()
                .await
                .map_err(|err| err.map_other(Into::into))?;

            delegations.push(Delegation {
                area,
                user,
                signature,
            });
        }

        Ok(Self {
            genesis,
            delegations,
        })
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
    NamespacePublicKey: Arbitrary<'a>,
    NamespaceSignature: Arbitrary<'a>,
    UserPublicKey: Arbitrary<'a> + Clone,
    UserSignature: Arbitrary<'a>,
{
    fn arbitrary(u: &mut arbitrary::Unstructured<'a>) -> arbitrary::Result<Self> {
        let genesis =
            Genesis::<NamespacePublicKey, NamespaceSignature, UserPublicKey>::arbitrary(u)?;

        let delegation_count = usize::arbitrary(u)? % 8;
        let mut delegations = Vec::with_capacity(delegation_count);

        if delegation_count > 0 {
            let area = match &genesis {
                Genesis::Owned(_) => Area::full(),
                Genesis::Communal(CommunalGenesis { user_key, .. }) => {
                    Area::new_subspace_area(user_key.clone())
                }
            };

            delegations.push(Delegation {
                area,
                user: UserPublicKey::arbitrary(u)?,
                signature: UserSignature::arbitrary(u)?,
            });
        }

        for i in 1..delegation_count {
            let prev_area = &delegations.get(i - 1).unwrap().area;
            let area = arbitrary_area_in_area(prev_area, u)?;
            delegations.push(Delegation {
                area,
                user: UserPublicKey::arbitrary(u)?,
                signature: UserSignature::arbitrary(u)?,
            });
        }

        Ok(RawCapability {
            genesis,
            delegations,
        })
    }
}
