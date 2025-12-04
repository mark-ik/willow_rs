use core::fmt;

#[cfg(feature = "dev")]
use arbitrary::Arbitrary;

use meadowcap::raw::InvalidCapability;

use signature::{Keypair, Signer};
use ufotofu::codec_prelude::*;

use crate::{
    meadowcap::raw::{Delegation, Genesis},
    prelude::*,
};

wrapper! {
    /// A [valid](https://willowprotocol.org/specs/meadowcap/index.html#cap_valid) read capability.
    ///
    /// [TODO]
    ///
    /// ```
    /// # #[cfg(feature = "dev")]
    /// use willow_data_model::{prelude::*, test_parameters::*};
    /// use meadowcap::*;
    ///
    /// # #[cfg(feature = "dev")] {
    /// let mut cap = ReadCapability::<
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
    #[derive(PartialEq, Eq, Clone)]
    #[cfg_attr(feature = "dev", derive(Arbitrary))]
    ReadCapability; meadowcap::ReadCapability<MCL, MCC, MPL, NamespaceId, NamespaceSignature, SubspaceId, SubspaceSignature>
}

impl fmt::Debug for ReadCapability {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}

impl ReadCapability {
    /// Returns the [receiver](https://willowprotocol.org/specs/meadowcap/index.html#cap_receiver) of this capability.
    ///
    /// [TODO]
    ///
    /// ```
    /// # #[cfg(feature = "dev")]
    /// use willow_data_model::{prelude::*, test_parameters::*};
    /// use meadowcap::*;
    ///
    /// # #[cfg(feature = "dev")] {
    /// let cap = ReadCapability::<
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
    pub fn receiver(&self) -> &SubspaceId {
        self.0.receiver()
    }

    /// Returns the [namespace id to which this grants access](https://willowprotocol.org/specs/meadowcap/index.html#cap_granted_namespace).
    ///
    /// [TODO]
    ///
    /// ```
    /// # #[cfg(feature = "dev")]
    /// use willow_data_model::{prelude::*, test_parameters::*};
    /// use meadowcap::*;
    ///
    /// # #[cfg(feature = "dev")] {
    /// let cap = ReadCapability::<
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
    pub fn granted_namespace(&self) -> &NamespaceId {
        self.0.granted_namespace()
    }

    /// Returns a reference to the [area to which this grants access](https://willowprotocol.org/specs/meadowcap/index.html#cap_granted_area), or `None` if there is no delegation step which restricts the initial area.
    ///
    /// [TODO]
    ///
    /// This method is slightly inconvenient to work with (you need special logic if there are no delegation steps), but it is efficient because it never explicitly creates a new area value. For the more convenient version, see [`granted_area`](ReadCapability::granted_area).
    ///
    /// ```
    /// # #[cfg(feature = "dev")]
    /// use willow_data_model::{prelude::*, test_parameters::*};
    /// use meadowcap::{*, raw::Delegation};
    ///
    /// # #[cfg(feature = "dev")] {
    /// let mut cap = ReadCapability::<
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
    pub fn granted_area_ref(&self) -> Option<&Area> {
        self.0.granted_area_ref().map(Into::into)
    }

    /// Returns the [`Genesis`] of this capability.
    ///
    /// [TODO]
    ///
    /// ```
    /// # #[cfg(feature = "dev")]
    /// use willow_data_model::{prelude::*, test_parameters::*};
    /// use meadowcap::{*, raw::*};
    ///
    /// # #[cfg(feature = "dev")] {
    /// let cap = ReadCapability::<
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
    ///         access_mode: AccessMode::Read,
    ///         namespace_key: Family,
    ///         user_key: Alfie,
    ///     }),
    /// );
    /// # }
    /// ```
    pub fn genesis(&self) -> &Genesis {
        self.0.genesis().into()
    }

    /// Returns `true` if and only if this is an owned capability.
    ///
    /// [TODO]
    ///
    /// ```
    /// # #[cfg(feature = "dev")]
    /// use willow_data_model::{prelude::*, test_parameters::*};
    /// use meadowcap::*;
    ///
    /// # #[cfg(feature = "dev")] {
    /// let owncap = ReadCapability::<
    ///     4, 4, 4,
    ///     TestNamespace,
    ///     TestNamespaceSignature,
    ///     TestSubspace,
    ///     TestSubspaceSignature,
    /// >::new_owned(&FamilySecret, Alfie);
    ///
    /// assert!(owncap.is_owned());
    ///
    /// let comcap = ReadCapability::<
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
        self.0.is_owned()
    }

    /// Returns the [`Delegations`](Delegation) of this capability as a slice.
    ///
    /// [TODO]
    ///
    /// ```
    /// # #[cfg(feature = "dev")]
    /// use willow_data_model::{prelude::*, test_parameters::*};
    /// use meadowcap::{*, raw::Delegation};
    ///
    /// # #[cfg(feature = "dev")] {
    /// let mut cap = ReadCapability::<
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
    pub fn delegations(&self) -> &[Delegation] {
        let inner_delegations = self.0.delegations();
        let as_delegation25_ptr = inner_delegations.as_ptr() as *const Delegation;

        // SAFETY: all necessary invariants are already upheld by the original slice, and the layout is identical because `willow25::meadowcap::raw::Delegation` is `repr(transparent)`
        unsafe { core::slice::from_raw_parts(as_delegation25_ptr, inner_delegations.len()) }
    }

    /// Creates a new [communal](https://willowprotocol.org/specs/meadowcap/index.html#communal_capabilities) read capability with no delegations.
    ///
    /// [TODO]
    ///
    /// ```
    /// # #[cfg(feature = "dev")]
    /// use willow_data_model::{prelude::*, test_parameters::*};
    /// use meadowcap::*;
    ///
    /// # #[cfg(feature = "dev")] {
    /// let cap = ReadCapability::<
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
    pub fn new_communal(namespace_key: NamespaceId, user_key: SubspaceId) -> Self {
        Self(meadowcap::ReadCapability::new_communal(
            namespace_key,
            user_key,
        ))
    }

    /// Creates a new [owned](https://willowprotocol.org/specs/meadowcap/index.html#owned_capabilities) read capability with no delegations.
    ///
    /// [TODO]
    ///
    /// ```
    /// # #[cfg(feature = "dev")]
    /// use willow_data_model::{prelude::*, test_parameters::*};
    /// use meadowcap::*;
    ///
    /// # #[cfg(feature = "dev")] {
    /// let cap = ReadCapability::<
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
    pub fn new_owned<NamespaceKeypair>(keypair: &NamespaceKeypair, user_key: SubspaceId) -> Self
    where
        NamespaceKeypair: Signer<NamespaceSignature> + Keypair<VerifyingKey = NamespaceId>,
    {
        Self(meadowcap::ReadCapability::new_owned(keypair, user_key))
    }

    /// Returns whether the given area is contained in the [granted area](ReadCapability::granted_area_ref) of this capability.
    ///
    /// [TODO]
    ///
    /// ```
    /// # #[cfg(feature = "dev")]
    /// use willow_data_model::{prelude::*, test_parameters::*};
    /// use meadowcap::*;
    ///
    /// # #[cfg(feature = "dev")] {
    /// let mut cap = ReadCapability::<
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
    pub fn includes_area(&self, area: &Area) -> bool {
        self.0.includes_area(area.into())
    }

    /// Returns by value the [area to which this grants access](https://willowprotocol.org/specs/meadowcap/index.html#cap_granted_area).
    ///
    /// [TODO]
    ///
    /// Prefer using [`includes`](ReadCapability::includes), [`includes_area`](ReadCapability::includes_area) or [`granted_area_ref`](ReadCapability::granted_area_ref) whenever applicable, as these are more efficient.
    ///
    /// ```
    /// # #[cfg(feature = "dev")]
    /// use willow_data_model::{prelude::*, test_parameters::*};
    /// use meadowcap::{*, raw::Delegation};
    ///
    /// # #[cfg(feature = "dev")] {
    /// let mut cap = ReadCapability::<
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
    pub fn granted_area(&self) -> Area {
        self.0.granted_area().into()
    }

    /// Returns whether the given [namespaced](Namespaced) [coordinate](Coordinatelike) is covered by this capability.
    ///
    /// [TODO]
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
    /// let mut cap = ReadCapability::<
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
        T: Namespaced + Coordinatelike + ?Sized,
    {
        self.0.includes(t)
    }

    /// Delegates this capability, returning an error if the resulting granted area would not be included in the previous granted area, or if the public key of the keypair was not the receiver of the capability pre-delegation.
    ///
    /// [TODO]
    pub fn try_delegate<UserKeypair>(
        &mut self,
        keypair: &UserKeypair,
        new_area: Area,
        new_receiver: SubspaceId,
    ) -> Result<(), InvalidCapability>
    where
        UserKeypair: Signer<SubspaceSignature> + Keypair<VerifyingKey = SubspaceId>,
    {
        self.0.try_delegate(keypair, new_area.into(), new_receiver)
    }

    /// Delegates this capability, panicking if the resulting granted area would not be included in the previous granted area, or if the public key of the keypair was not the receiver of the capability pre-delegation.
    ///
    /// [TODO]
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

/// Implements encoding according to the [encode_mc_capability](https://willowprotocol.org/specs/encodings/index.html#encode_mc_capability) encoding function.
impl Encodable for ReadCapability {
    async fn encode<C>(&self, consumer: &mut C) -> Result<(), C::Error>
    where
        C: BulkConsumer<Item = u8> + ?Sized,
    {
        self.0.encode(consumer).await
    }
}

impl EncodableKnownLength for ReadCapability {
    fn len_of_encoding(&self) -> usize {
        self.0.len_of_encoding()
    }
}

/// Implements decoding according to the [EncodeMcCapability](https://willowprotocol.org/specs/encodings/index.html#EncodeMcCapability) encoding relation, and further errors if the decoded capability is a read capability.
impl Decodable for ReadCapability {
    type ErrorReason = Blame;

    async fn decode<P>(
        producer: &mut P,
    ) -> Result<Self, DecodeError<P::Final, P::Error, Self::ErrorReason>>
    where
        P: BulkProducer<Item = u8> + ?Sized,
        Self: Sized,
    {
        meadowcap::ReadCapability::<
            MCL,
            MCC,
            MPL,
            NamespaceId,
            NamespaceSignature,
            SubspaceId,
            SubspaceSignature,
        >::decode(producer)
        .await
        .map(Into::into)
    }
}

/// Implements decoding according to the [encode_mc_capability](https://willowprotocol.org/specs/encodings/index.html#encode_mc_capability) encoding function, and further errors if the decoded capability is a read capability.
impl DecodableCanonic for ReadCapability {
    type ErrorCanonic = Blame;

    async fn decode_canonic<P>(
        producer: &mut P,
    ) -> Result<Self, DecodeError<P::Final, P::Error, Self::ErrorCanonic>>
    where
        P: BulkProducer<Item = u8> + ?Sized,
        Self: Sized,
    {
        meadowcap::ReadCapability::<
            MCL,
            MCC,
            MPL,
            NamespaceId,
            NamespaceSignature,
            SubspaceId,
            SubspaceSignature,
        >::decode_canonic(producer)
        .await
        .map(Into::into)
    }
}
