//! Provides abstractions for [privately encoding areas relative to other areas](https://willowprotocol.org/specs/encodings/index.html#enc_private_areas) and [private interests](https://willowprotocol.org/specs/pio/index.html#pio_private_interests). You probably don't need to interact with this unless you are building your own private encoding scheme.

#[cfg(feature = "dev")]
use arbitrary::Arbitrary;

use crate::entry::Entry;
use crate::groupings::{Area, subspace_includes_subspace};
use crate::paths::Path;
use crate::prelude::{Keylike, Namespaced};

#[derive(Clone, PartialEq, Eq, PartialOrd, Ord, Debug, Hash)]
/// Confidential data that relates to determining the [`AreasOfInterest`] that peers might be interested in synchronising.
pub struct PrivateInterest<const MCL: usize, const MCC: usize, const MPL: usize, N, S> {
    namespace: N,
    subspace: Option<S>,
    path: Path<MCL, MCC, MPL>,
}

impl<const MCL: usize, const MCC: usize, const MPL: usize, N, S>
    PrivateInterest<MCL, MCC, MPL, N, S>
{
    /// Returns a new [`PrivateInterest`] with the gives attributes.
    pub fn new(namespace_id: N, subspace_id: Option<S>, path: Path<MCL, MCC, MPL>) -> Self {
        Self {
            namespace: namespace_id,
            subspace: subspace_id,
            path,
        }
    }

    /// Returns the Namespace ID of this [`PrivateInterest`].
    pub fn namespace(&self) -> &N {
        &self.namespace
    }

    /// Returns the specific SubspaceId of this [`PrivateInterest`], if present. `None` denotes interest in all subspaces of the namespace.
    pub fn subspace(&self) -> Option<&S> {
        self.subspace.as_ref()
    }

    /// Returns the path of this [`PrivateInterest`].
    pub fn path(&self) -> &Path<MCL, MCC, MPL> {
        &self.path
    }
}

impl<const MCL: usize, const MCC: usize, const MPL: usize, N: PartialEq, S: PartialEq + Clone>
    PrivateInterest<MCL, MCC, MPL, N, S>
{
    /// Returns `true` is this [`PrivateInterest`] is [more specific](https://willowprotocol.org/specs/pio/index.html#pi_more_specific) than `other`.
    pub fn is_more_specific(&self, other: &Self) -> bool {
        self.namespace == other.namespace
            && subspace_includes_subspace(other.subspace(), self.subspace())
            && self.path.is_prefixed_by(&other.path)
    }

    /// Returns `true` is this [`PrivateInterest`] is [disjoint](https://willowprotocol.org/specs/pio/index.html#pi_disjoint) from `other`, namely that there is no [`Entry`] which can be included in both.
    pub fn is_disjoint(&self, other: &Self) -> bool {
        if self.namespace != other.namespace {
            return true;
        }

        if !subspace_includes_subspace(self.subspace(), other.subspace()) {
            return true;
        }

        if !self.path.is_related_to(&other.path) {
            return true;
        }

        false
    }

    /// Returns `true` is this [`PrivateInterest`] is [less specific](https://willowprotocol.org/specs/pio/index.html#pi_less_specific) than `other`.
    pub fn is_less_specific(&self, other: &Self) -> bool {
        other.is_more_specific(self)
    }

    /// Returns `true` is this [`PrivateInterest`] is [comparable](https://willowprotocol.org/specs/pio/index.html#pi_comparable) to `other`.
    pub fn is_comparable(&self, other: &Self) -> bool {
        self.is_more_specific(other) || other.is_more_specific(other)
    }

    /// Returns true if `self` and `other` are [awkward](https://willowprotocol.org/specs/pio/index.html#pi_awkward), meaning they are neither [comparable](https://willowprotocol.org/specs/pio/index.html#pi_comparable) nor [disjoint](https://willowprotocol.org/specs/pio/index.html#pi_disjoint).
    pub fn awkward(&self, other: &Self) -> bool {
        !self.is_comparable(other) && !self.is_disjoint(other)
    }
}

impl<const MCL: usize, const MCC: usize, const MPL: usize, N: PartialEq, S: PartialEq + Clone>
    PrivateInterest<MCL, MCC, MPL, N, S>
{
    /// Returns `true` if the given [`Entry`] is included by `self`.
    pub fn includes_entry<PD>(&self, entry: &Entry<MCL, MCC, MPL, N, S, PD>) -> bool {
        &self.namespace == entry.wdm_namespace_id()
            && self
                .subspace()
                .map(|subspace_id| subspace_id == entry.wdm_subspace_id())
                .unwrap_or(true)
            && self.path.is_prefix_of(entry.wdm_path())
    }
}

impl<const MCL: usize, const MCC: usize, const MPL: usize, N, S: PartialEq + Clone>
    PrivateInterest<MCL, MCC, MPL, N, S>
{
    /// Returns `true` if the given [`Area`] in included by `self`.
    pub fn includes_area(&self, area: &Area<MCL, MCC, MPL, S>) -> bool {
        //self.subspace_id.includes_area_subspace(area.subspace())
        subspace_includes_subspace(self.subspace(), area.subspace())
            && self.path.is_prefix_of(area.path())
    }

    /// Returns `true` if the given [`Area`] in related to `self`.
    pub fn is_related_to_area(&self, area: &Area<MCL, MCC, MPL, S>) -> bool {
        subspace_includes_subspace(self.subspace(), area.subspace())
            && self.path.is_related_to(area.path())
    }
}

impl<const MCL: usize, const MCC: usize, const MPL: usize, N, S: PartialEq>
    PrivateInterest<MCL, MCC, MPL, N, S>
{
    /// Returns `true` if `self` [almost includes](https://willowprotocol.org/specs/encodings/index.html#almost_include) the given [`Area`].
    pub fn almost_includes_area(&self, area: &Area<MCL, MCC, MPL, S>) -> bool {
        let subspace_is_fine = match (self.subspace(), area.subspace()) {
            (Some(self_id), Some(other_id)) => self_id == other_id,
            _ => true,
        };

        subspace_is_fine && self.path.is_related_to(area.path())
    }
}

impl<const MCL: usize, const MCC: usize, const MPL: usize, N: Clone, S: Clone>
    PrivateInterest<MCL, MCC, MPL, N, S>
{
    /// Clones self, but replaces the subspace id with `any`.
    pub fn relax(&self) -> Self {
        let mut cloned = self.clone();

        if self.subspace.is_some() {
            cloned.subspace = None;
        }

        cloned
    }
}

#[cfg(feature = "dev")]
impl<'a, const MCL: usize, const MCC: usize, const MPL: usize, N, S> Arbitrary<'a>
    for PrivateInterest<MCL, MCC, MPL, N, S>
where
    N: Arbitrary<'a>,
    S: Arbitrary<'a>,
{
    fn arbitrary(u: &mut arbitrary::Unstructured<'a>) -> arbitrary::Result<Self> {
        let namespace: N = Arbitrary::arbitrary(u)?;
        let is_any = Arbitrary::arbitrary(u)?;
        let path: Path<MCL, MCC, MPL> = Arbitrary::arbitrary(u)?;

        if is_any {
            Ok(Self {
                namespace,
                subspace: None,
                path,
            })
        } else {
            Ok(Self {
                namespace,
                subspace: Some(Arbitrary::arbitrary(u)?),
                path,
            })
        }
    }
}

#[derive(Debug)]
/// The immutable [`PrivateAreaContext`](https://willowprotocol.org/specs/encodings/index.html#PrivateAreaContext) necessary to privately encode an [`Area`] relative to another ][`Area`] which [almost includes](https://willowprotocol.org/specs/encodings/index.html#pi_amost_include) it.
pub struct PrivateAreaContext<const MCL: usize, const MCC: usize, const MPL: usize, N, S> {
    /// The [`PrivateInterest`] to be kept private.
    private: PrivateInterest<MCL, MCC, MPL, N, S>,

    /// The almost containing Area relative to which we encode.
    rel: Area<MCL, MCC, MPL, S>,
}

/// An error arising from trying to construct an invalid [`PrivateAreaContext`].
#[derive(Debug, Clone, Copy)]
pub struct AreaNotAlmostIncludedError;

impl core::fmt::Display for AreaNotAlmostIncludedError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        core::fmt::Display::fmt("ComponentsNotRelatedError", f)
    }
}

impl core::error::Error for AreaNotAlmostIncludedError {}

impl<const MCL: usize, const MCC: usize, const MPL: usize, N, S>
    PrivateAreaContext<MCL, MCC, MPL, N, S>
{
    /// Returns a new [`PrivateInterest`] with the given `private` and `rel` attributes. Will fail if the given [`PrivateInterest`]'s path is not a prefix of `rel`'s path.
    pub fn new(
        private: PrivateInterest<MCL, MCC, MPL, N, S>,
        rel: Area<MCL, MCC, MPL, S>,
    ) -> Result<Self, AreaNotAlmostIncludedError> {
        if !private.path.is_prefix_of(rel.path()) {
            return Err(AreaNotAlmostIncludedError);
        }

        Ok(Self { private, rel })
    }

    /// Returns the [`PrivateInterest`] of this [`PrivateAreaContext`].
    pub fn private(&self) -> &PrivateInterest<MCL, MCC, MPL, N, S> {
        &self.private
    }

    /// Returns the relative [`Area`] of this [`PrivateAreaContext`].
    pub fn rel(&self) -> &Area<MCL, MCC, MPL, S> {
        &self.rel
    }
}

#[cfg(feature = "dev")]
impl<'a, const MCL: usize, const MCC: usize, const MPL: usize, N, S> Arbitrary<'a>
    for PrivateAreaContext<MCL, MCC, MPL, N, S>
where
    N: Arbitrary<'a>,
    S: Arbitrary<'a>,
{
    fn arbitrary(u: &mut arbitrary::Unstructured<'a>) -> arbitrary::Result<Self> {
        Ok(Self {
            private: Arbitrary::arbitrary(u)?,
            rel: Arbitrary::arbitrary(u)?,
        })
    }
}
