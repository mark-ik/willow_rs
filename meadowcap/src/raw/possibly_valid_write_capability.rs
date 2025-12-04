use core::fmt;

#[cfg(feature = "dev")]
use arbitrary::Arbitrary;

use signature::Verifier;

use ufotofu::codec_prelude::*;

use willow_data_model::prelude::*;

use crate::{
    WriteCapability,
    raw::{AccessMode, Delegation, Genesis, InvalidCapability},
};

use super::RawCapability;

/// A write capability that has not been checked for [validity](https://willowprotocol.org/specs/meadowcap/index.html#cap_valid).
///
/// This is a low-level type. If possible, you should prefer using [`WriteCapability`](crate::WriteCapability).
///
/// ```
/// # #[cfg(feature = "dev")]
/// use willow_data_model::{prelude::*, test_parameters::*};
/// use meadowcap::raw::*;
///
/// # #[cfg(feature = "dev")] {
/// let mut cap = PossiblyValidWriteCapability::<
///     4, 4, 4,
///     TestNamespace,
///     TestNamespaceSignature,
///     TestSubspace,
///     TestSubspaceSignature,
/// >::new_communal(Family, Alfie);
///
/// assert_eq!(cap.receiver(), &Alfie);
///
/// let delegation = Delegation {
///     area: Area::new_subspace_area(Alfie),
///     user: Betty,
///     signature: AlfieSignature,
/// };
///
/// cap.append_delegation(delegation.clone());
///
/// assert_eq!(cap.receiver(), &Betty);
/// # }
/// ```
#[derive(Clone, PartialEq, Eq, Hash)]
pub struct PossiblyValidWriteCapability<
    const MCL: usize,
    const MCC: usize,
    const MPL: usize,
    NamespacePublicKey,
    NamespaceSignature,
    UserPublicKey,
    UserSignature,
> {
    pub(crate) inner: RawCapability<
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
    for PossiblyValidWriteCapability<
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
        f.debug_struct("PossiblyValidWriteCapability")
            .field("genesis", &self.inner.genesis)
            .field("delegations", &self.inner.delegations)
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
    /// ```
    /// # #[cfg(feature = "dev")]
    /// use willow_data_model::{prelude::*, test_parameters::*};
    /// use meadowcap::raw::*;
    ///
    /// # #[cfg(feature = "dev")] {
    /// let cap = PossiblyValidWriteCapability::<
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

    /// Returns the [namespace id to which this grants access](https://willowprotocol.org/specs/meadowcap/index.html#cap_granted_namespace) (assuming this capability is valid).
    ///
    /// ```
    /// # #[cfg(feature = "dev")]
    /// use willow_data_model::{prelude::*, test_parameters::*};
    /// use meadowcap::raw::*;
    ///
    /// # #[cfg(feature = "dev")] {
    /// let cap = PossiblyValidWriteCapability::<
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

    /// Returns a reference to the [area to which this grants access](https://willowprotocol.org/specs/meadowcap/index.html#cap_granted_area) (assuming this capability is valid), or `None` if there is no delegation step which restricts the initial area.
    ///
    /// This method is slightly inconvenient to work with (you need special logic if there are no delegation steps), but it is efficient because it never explicitly creates a new area value. For the more convenient version, see [`granted_area`](PossiblyValidWriteCapability::granted_area).
    ///
    /// ```
    /// # #[cfg(feature = "dev")]
    /// use willow_data_model::{prelude::*, test_parameters::*};
    /// use meadowcap::raw::*;
    ///
    /// # #[cfg(feature = "dev")] {
    /// let mut cap = PossiblyValidWriteCapability::<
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
    /// let cap = PossiblyValidWriteCapability::<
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
    /// let owncap = PossiblyValidWriteCapability::<
    ///     4, 4, 4,
    ///     TestNamespace,
    ///     TestNamespaceSignature,
    ///     TestSubspace,
    ///     TestSubspaceSignature,
    /// >::new_owned(Family, Alfie, FamilySignature);
    ///
    /// assert!(owncap.is_owned());
    ///
    /// let comcap = PossiblyValidWriteCapability::<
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
    /// let mut cap = PossiblyValidWriteCapability::<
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
    /// let cap = PossiblyValidWriteCapability::<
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
            inner: RawCapability::new_communal(super::AccessMode::Write, namespace_key, user_key),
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
    /// let cap = PossiblyValidWriteCapability::<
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
            inner: RawCapability::new_owned(
                super::AccessMode::Write,
                namespace_key,
                user_key,
                initial_authorisation,
            ),
        }
    }

    /// Converts `self` into a [`WriteCapability`] **without enforcing [validity](https://willowprotocol.org/specs/meadowcap/index.html#cap_valid)**.
    ///
    /// See [`into_write_capability`](PossiblyValidWriteCapability::into_write_capability) for the safe (but less performant) version of this.
    ///
    /// ```
    /// # #[cfg(feature = "dev")]
    /// use willow_data_model::{prelude::*, test_parameters::*};
    /// use meadowcap::raw::*;
    ///
    /// # #[cfg(feature = "dev")] {
    /// let cap = PossiblyValidWriteCapability::<
    ///     4, 4, 4,
    ///     TestNamespace,
    ///     TestNamespaceSignature,
    ///     TestSubspace,
    ///     TestSubspaceSignature,
    /// >::new_communal(Family, Alfie);
    ///
    /// // Safe to do:
    /// let write_cap = unsafe { cap.into_write_capability_unchecked() };
    /// # }
    /// ```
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
    UserPublicKey: PartialEq,
{
    /// Returns whether the given area is contained in the [granted area](PossiblyValidWriteCapability::granted_area_ref) of this capability.
    ///
    /// ```
    /// # #[cfg(feature = "dev")]
    /// use willow_data_model::{prelude::*, test_parameters::*};
    /// use meadowcap::raw::*;
    ///
    /// # #[cfg(feature = "dev")] {
    /// let mut cap = PossiblyValidWriteCapability::<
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

    /// Appends a new [`Delegation`] to this capability, returning an error if the resulting granted area would not be included in the previous granted area. **Does not verify any signatures.**
    ///
    /// ```
    /// # #[cfg(feature = "dev")]
    /// use willow_data_model::{prelude::*, test_parameters::*};
    /// use meadowcap::raw::*;
    ///
    /// # #[cfg(feature = "dev")] {
    /// let mut cap = PossiblyValidWriteCapability::<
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
    ///     signature: GemmaSignature, // Signature is invalid, but this is not checked.
    /// };
    ///
    /// assert!(cap.try_append_delegation(contained_delegation).is_ok());
    ///
    /// let invalid_delegation = Delegation {
    ///     area: Area::full(), // Greater area than the granted area of `cap`.
    ///     user: Betty,
    ///     signature: AlfieSignature,
    /// };
    ///
    /// assert!(cap.try_append_delegation(invalid_delegation).is_err());
    /// # }
    /// ```
    pub fn try_append_delegation(
        &mut self,
        delegation: Delegation<MCL, MCC, MPL, UserPublicKey, UserSignature>,
    ) -> Result<(), InvalidCapability> {
        self.inner.try_append_delegation(delegation)
    }

    /// Appends a new [`Delegation`] to this capability, panicking if the resulting granted area would not be included in the previous granted area. **Does not verify any signatures.**
    ///
    /// ```
    /// # #[cfg(feature = "dev")]
    /// use willow_data_model::{prelude::*, test_parameters::*};
    /// use meadowcap::raw::*;
    ///
    /// # #[cfg(feature = "dev")] {
    /// let mut cap = PossiblyValidWriteCapability::<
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
    ///     signature: GemmaSignature, // Signature is invalid, but this is not checked.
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
    /// let mut cap = PossiblyValidWriteCapability::<
    ///     4, 4, 4,
    ///     TestNamespace,
    ///     TestNamespaceSignature,
    ///     TestSubspace,
    ///     TestSubspaceSignature,
    /// >::new_communal(Family, Alfie);
    ///
    /// let invalid_delegation = Delegation {
    ///     area: Area::full(), // Greater area than the granted area of `cap`.
    ///     user: Betty,
    ///     signature: AlfieSignature,
    /// };
    ///
    /// // Panics.
    /// cap.append_delegation(invalid_delegation)
    /// # }
    /// # #[cfg(not(feature = "dev"))] {panic!()}
    /// ```
    pub fn append_delegation(
        &mut self,
        delegation: Delegation<MCL, MCC, MPL, UserPublicKey, UserSignature>,
    ) {
        self.inner.append_delegation(delegation)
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
    NamespacePublicKey: Verifier<NamespaceSignature> + EncodableKnownLength,
    NamespaceSignature: EncodableKnownLength,
    UserPublicKey: Verifier<UserSignature> + EncodableKnownLength + PartialEq,
    UserSignature: EncodableKnownLength,
{
    /// Appends a new [`Delegation`] to this capability, returning an error if the resulting granted area would not be included in the previous granted area or if the signature is invalid.
    ///
    /// ```
    /// # #[cfg(feature = "dev")]
    /// use willow_data_model::{prelude::*, test_parameters::*};
    /// use meadowcap::raw::*;
    ///
    /// # #[cfg(feature = "dev")] {
    /// let mut cap = PossiblyValidWriteCapability::<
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
    /// assert!(cap.try_append_delegation_checking_validity(contained_delegation).is_ok());
    ///
    /// // Once more, delegating to Gemma now.
    /// assert!(cap.try_append_delegation_checking_validity(Delegation {
    ///     area: Area::new_subspace_area(Alfie),
    ///     user: Gemma,
    ///     signature: BettySignature,
    /// }).is_ok());
    ///
    /// let invalid_delegation = Delegation {
    ///     area: Area::new_subspace_area(Alfie),
    ///     user: Dalton,
    ///     signature: DaltonSignature, // Invalid signature, Betty should have signed this.
    /// };
    ///
    /// assert!(cap.try_append_delegation_checking_validity(invalid_delegation).is_err());
    /// # }
    /// ```
    pub fn try_append_delegation_checking_validity(
        &mut self,
        delegation: Delegation<MCL, MCC, MPL, UserPublicKey, UserSignature>,
    ) -> Result<(), InvalidCapability> {
        self.inner
            .try_append_delegation_checking_validity(delegation)
    }

    /// Appends a new [`Delegation`] to this capability, panicking if the resulting granted area would not be included in the previous granted area or if the signature is invalid.
    ///
    /// ```
    /// # #[cfg(feature = "dev")]
    /// use willow_data_model::{prelude::*, test_parameters::*};
    /// use meadowcap::raw::*;
    ///
    /// # #[cfg(feature = "dev")] {
    /// let mut cap = PossiblyValidWriteCapability::<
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
    /// cap.append_delegation_checking_validity(contained_delegation);
    /// # }
    /// ```
    ///
    /// ```should_panic
    /// # #[cfg(feature = "dev")]
    /// use willow_data_model::{prelude::*, test_parameters::*};
    /// use meadowcap::raw::*;
    ///
    /// # #[cfg(feature = "dev")] {
    /// let mut cap = PossiblyValidWriteCapability::<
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
    /// cap.append_delegation_checking_validity(invalid_delegation)
    /// # }
    /// # #[cfg(not(feature = "dev"))] {panic!()}
    /// ```
    pub fn append_delegation_checking_validity(
        &mut self,
        delegation: Delegation<MCL, MCC, MPL, UserPublicKey, UserSignature>,
    ) {
        self.try_append_delegation_checking_validity(delegation)
            .unwrap()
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
    UserPublicKey: PartialEq + Clone,
{
    /// Returns by value the [area to which this grants access](https://willowprotocol.org/specs/meadowcap/index.html#cap_granted_area) (assuming this capability is valid).
    ///
    /// Prefer using [`includes`](PossiblyValidWriteCapability::includes), [`includes_area`](PossiblyValidWriteCapability::includes_area) or [`granted_area_ref`](PossiblyValidWriteCapability::granted_area_ref) whenever applicable, as these are more efficient.
    ///
    /// ```
    /// # #[cfg(feature = "dev")]
    /// use willow_data_model::{prelude::*, test_parameters::*};
    /// use meadowcap::raw::*;
    ///
    /// # #[cfg(feature = "dev")] {
    /// let mut cap = PossiblyValidWriteCapability::<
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
    /// let mut cap = PossiblyValidWriteCapability::<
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
    NamespacePublicKey: Verifier<NamespaceSignature> + EncodableKnownLength,
    NamespaceSignature: EncodableKnownLength,
    UserPublicKey: Verifier<UserSignature> + EncodableKnownLength + PartialEq,
    UserSignature: EncodableKnownLength,
{
    /// Returns whether this capability is [valid](https://willowprotocol.org/specs/meadowcap/index.html#cap_valid).
    pub fn is_valid(&self) -> bool {
        self.inner.is_valid()
    }

    /// Converts `self` into a [`WriteCapability`], or returning `Err(self)` if `self` is not [valid](https://willowprotocol.org/specs/meadowcap/index.html#cap_valid).
    ///
    /// See [`into_write_capability_unchecked`](PossiblyValidWriteCapability::into_write_capability_unchecked) for the unsafesafe (but more efficient) version of this.
    ///
    /// ```
    /// # #[cfg(feature = "dev")]
    /// use willow_data_model::{prelude::*, test_parameters::*};
    /// use meadowcap::raw::*;
    ///
    /// # #[cfg(feature = "dev")] {
    /// let mut cap = PossiblyValidWriteCapability::<
    ///     4, 4, 4,
    ///     TestNamespace,
    ///     TestNamespaceSignature,
    ///     TestSubspace,
    ///     TestSubspaceSignature,
    /// >::new_communal(Family, Alfie);
    ///
    /// assert!(cap.clone().into_write_capability().is_ok());
    ///
    /// let delegation = Delegation {
    ///     area: Area::new_subspace_area(Alfie),
    ///     user: Betty,
    ///     signature: BettySignature, // Invalid signature
    /// };
    ///
    /// cap.append_delegation(delegation.clone());
    ///
    /// assert!(cap.into_write_capability().is_err());
    /// # }
    /// ```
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
    for PossiblyValidWriteCapability<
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
            Ok(Self { inner: decoded })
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
    for PossiblyValidWriteCapability<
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
        let mut raw_cap: RawCapability<
            MCL,
            MCC,
            MPL,
            NamespacePublicKey,
            NamespaceSignature,
            UserPublicKey,
            UserSignature,
        > = Arbitrary::arbitrary(u)?;

        match raw_cap.genesis {
            Genesis::Communal(super::CommunalGenesis {
                ref mut access_mode,
                ..
            }) => {
                *access_mode = AccessMode::Write;
            }
            Genesis::Owned(super::OwnedGenesis {
                ref mut access_mode,
                ..
            }) => {
                *access_mode = AccessMode::Write;
            }
        }

        Ok(Self { inner: raw_cap })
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
    From<
        WriteCapability<
            MCL,
            MCC,
            MPL,
            NamespacePublicKey,
            NamespaceSignature,
            UserPublicKey,
            UserSignature,
        >,
    >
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
    fn from(
        value: WriteCapability<
            MCL,
            MCC,
            MPL,
            NamespacePublicKey,
            NamespaceSignature,
            UserPublicKey,
            UserSignature,
        >,
    ) -> Self {
        value.inner
    }
}
