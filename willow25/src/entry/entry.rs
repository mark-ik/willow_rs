use core::cmp::Ordering;
use core::fmt;

#[cfg(feature = "dev")]
use arbitrary::Arbitrary;

use willow_data_model::prelude as wdm;

use crate::prelude::*;

/// The metadata associated with each Willow [Payload](https://willowprotocol.org/specs/data-model/index.html#Payload) string.
///
/// [Entries](https://willowprotocol.org/specs/data-model/index.html#Entry) are the central concept in Willow. In order to make any bytestring of data accessible to Willow, you need to create an Entry describing its metadata. Specifically, an Entry consists of
///
/// - a [namespace_id](https://willowprotocol.org/specs/data-model/index.html#entry_namespace_id) (roughly, this addresses a universe of Willow data, fully independent from all data (i.e., Entries) of different namespace ids) of type [`NamespaceId`],
/// - a [subspace_id](https://willowprotocol.org/specs/data-model/index.html#entry_subspace_id) (roughly, a fully indendent part of a namespace, typically subspaces correspond to individual users) of type [`SubspaceId`],
/// - a [path](https://willowprotocol.org/specs/data-model/index.html#entry_path) (roughly, a file-system-like way of arranging payloads hierarchically within a subspace) of type [`Path`],
/// - a [timestamp](https://willowprotocol.org/specs/data-model/index.html#entry_timestamp) (newer Entries can overwrite certain older Entries) of type [`Timestamp`],
/// - a [payload_length](https://willowprotocol.org/specs/data-model/index.html#entry_payload_length) (the length of the payload string), and
/// - a [payload_digest](https://willowprotocol.org/specs/data-model/index.html#entry_payload_digest) (a secure hash of the payload string being inserted into Willow) of type [`PayloadDigest`].
///
/// To access these six fields, use the methods of the [`Entrylike`] trait (which [`Entry`] implements). The [`EntrylikeExt`] trait provides additional helper methods, for example, methods to check which Entries can delete which other Entries.
///
/// To create Entries, use the [`Entry::builder`] or [`Entry::prefilled_builder`] functions.
///
/// # Example
///
/// ```
/// use willow25::prelude::*;
///
/// let entry = Entry::builder()
///     .namespace_id([0; 32].into())
///     .subspace_id([1; 32].into())
///     .path(path!("/vacation/plan"))
///     .timestamp(12345)
///     .payload_digest([77; 32].into())
///     .payload_length(17)
///     .build().unwrap();
///
/// assert_eq!(*entry.subspace_id(), [1; 32].into());
///
/// let newer = Entry::prefilled_builder(&entry).timestamp(99999).build().unwrap();
/// assert!(newer.prunes(&entry));
/// ```
///
/// [Spec definition](https://willowprotocol.org/specs/data-model/index.html#Entry).
#[derive(PartialEq, Eq, PartialOrd, Ord, Clone, Hash)]
#[cfg_attr(feature = "dev", derive(Arbitrary))]
#[repr(transparent)]
pub struct Entry(pub(crate) wdm::Entry<MCL, MCC, MPL, NamespaceId, SubspaceId, PayloadDigest>);

impl fmt::Debug for Entry {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}

impl Entry {
    /// Creates a builder for [`Entry`].
    ///
    /// # Examples
    ///
    /// ```
    /// use willow25::prelude::*;
    ///
    /// // Supplying incomplete data errors.
    /// assert!(
    ///     Entry::builder()
    ///     .path(path!(""))
    ///     .namespace_id([0; 32].into())
    ///     .subspace_id([1; 32].into())
    ///     .payload_digest([77; 32].into())
    ///     // timestamp and payload_length are missing!
    ///     .build().is_err()
    /// );
    ///
    /// // Supplying all necessary data yields an entry.
    /// let entry = Entry::builder()
    ///     .namespace_id([0; 32].into())
    ///     .subspace_id([1; 32].into())
    ///     .path(path!(""))
    ///     .timestamp(12345)
    ///     .payload_digest([77; 32].into())
    ///     .payload_length(17)
    ///     .build().unwrap();
    ///
    /// assert_eq!(*entry.subspace_id(), [1; 32].into());
    /// ```
    pub fn builder() -> EntryBuilder {
        EntryBuilder(wdm::Entry::builder())
    }

    /// Creates a builder which is prefilled with the data from some other entry.
    ///
    /// Use this function to create modified copies of entries.
    ///
    /// # Examples
    ///
    /// ```
    /// use willow25::prelude::*;
    ///
    /// // Supplying all necessary data yields an entry.
    /// let first_entry = Entry::builder()
    ///     .namespace_id([0; 32].into())
    ///     .subspace_id([1; 32].into())
    ///     .path(path!(""))
    ///     .timestamp(12345)
    ///     .payload_digest([77; 32].into())
    ///     .payload_length(17)
    ///     .build().unwrap();
    ///
    /// assert_eq!(*first_entry.payload_digest(), [77; 32].into());
    ///
    /// let second_entry = Entry::prefilled_builder(&first_entry)
    ///     .timestamp(67890)
    ///     .payload_digest([78; 32].into())
    ///     .payload_length(4)
    ///     .build().unwrap();
    ///
    /// assert_eq!(*second_entry.payload_digest(), [78; 32].into());
    /// ```
    pub fn prefilled_builder<E>(source: &E) -> EntryBuilder
    where
        E: Entrylike,
    {
        EntryBuilder(wdm::Entry::prefilled_builder(source))
    }
}

impl AsRef<wdm::Entry<MCL, MCC, MPL, NamespaceId, SubspaceId, PayloadDigest>> for Entry {
    fn as_ref(&self) -> &wdm::Entry<MCL, MCC, MPL, NamespaceId, SubspaceId, PayloadDigest> {
        &self.0
    }
}

impl AsRef<Entry> for wdm::Entry<MCL, MCC, MPL, NamespaceId, SubspaceId, PayloadDigest> {
    fn as_ref(&self) -> &Entry {
        // Safe because `Entry` is `#[rep(transparent)]`.
        unsafe { &*(self as *const Self as *const Entry) }
    }
}

impl wdm::Keylike<MCL, MCC, MPL, SubspaceId> for Entry {
    fn wdm_subspace_id(&self) -> &SubspaceId {
        wdm::Keylike::wdm_subspace_id(&self.0)
    }

    fn wdm_path(&self) -> &wdm::Path<MCL, MCC, MPL> {
        wdm::Keylike::wdm_path(&self.0)
    }
}

impl Keylike for Entry {
    fn subspace_id(&self) -> &SubspaceId {
        wdm::Keylike::wdm_subspace_id(&self.0)
    }

    fn path(&self) -> &Path {
        wdm::Keylike::wdm_path(&self.0).as_ref()
    }
}

impl wdm::Entrylike<MCL, MCC, MPL, NamespaceId, SubspaceId, PayloadDigest> for Entry {
    fn wdm_namespace_id(&self) -> &NamespaceId {
        self.0.wdm_namespace_id()
    }

    fn wdm_timestamp(&self) -> Timestamp {
        self.0.wdm_timestamp()
    }

    fn wdm_payload_length(&self) -> u64 {
        self.0.wdm_payload_length()
    }

    fn wdm_payload_digest(&self) -> &PayloadDigest {
        self.0.wdm_payload_digest()
    }
}

impl Entrylike for Entry {
    fn namespace_id(&self) -> &NamespaceId {
        wdm::Entrylike::wdm_namespace_id(&self.0)
    }

    fn timestamp(&self) -> Timestamp {
        wdm::Entrylike::wdm_timestamp(&self.0)
    }

    fn payload_length(&self) -> u64 {
        wdm::Entrylike::wdm_payload_length(&self.0)
    }

    fn payload_digest(&self) -> &PayloadDigest {
        wdm::Entrylike::wdm_payload_digest(&self.0)
    }
}
