use std::cmp::Ordering;

#[cfg(feature = "dev")]
use arbitrary::Arbitrary;

use bab_rs::William3Hasher;
use willow_data_model::prelude as wdm;

use crate::prelude::*;

/// Builder for [`Entry`].
#[repr(transparent)]
pub struct EntryBuilder(wdm::EntryBuilder<MCL, MCC, MPL, NamespaceId, SubspaceId, PayloadDigest>);

impl EntryBuilder {
    /// Sets the [namespace_id](https://willowprotocol.org/specs/data-model/index.html#entry_namespace_id) of the entry being built.
    pub fn namespace_id(&mut self, value: NamespaceId) -> &mut Self {
        let new = self;
        new.0.namespace_id(value);
        new
    }

    /// Sets the [subspace_id](https://willowprotocol.org/specs/data-model/index.html#entry_subspace_id) of the entry being built.
    pub fn subspace_id(&mut self, value: SubspaceId) -> &mut Self {
        let new = self;
        new.0.subspace_id(value);
        new
    }

    /// Sets the [path](https://willowprotocol.org/specs/data-model/index.html#entry_path) of the entry being built.
    pub fn path(&mut self, value: Path) -> &mut Self {
        let new = self;
        new.0.path(value.into());
        new
    }

    /// Sets the [timestamp](https://willowprotocol.org/specs/data-model/index.html#entry_timestamp) of the entry being built.
    pub fn timestamp(&mut self, value: Timestamp) -> &mut Self {
        let new = self;
        new.0.timestamp(value);
        new
    }

    /// Sets the [payload_length](https://willowprotocol.org/specs/data-model/index.html#entry_payload_length) of the entry being built.
    pub fn payload_length(&mut self, value: u64) -> &mut Self {
        let new = self;
        new.0.payload_length(value);
        new
    }

    /// Sets the [payload_digest](https://willowprotocol.org/specs/data-model/index.html#entry_payload_digest) of the entry being built.
    pub fn payload_digest(&mut self, value: PayloadDigest) -> &mut Self {
        let new = self;
        new.0.payload_digest(value);
        new
    }

    /// Sets the [payload_length](https://willowprotocol.org/specs/data-model/index.html#entry_payload_length) and [payload_digest](https://willowprotocol.org/specs/data-model/index.html#entry_payload_digest) of the entry being built to those of the given [Payload](https://willowprotocol.org/specs/data-model/index.html#Payload).
    ///
    /// ```
    /// use willow25::prelude::*;
    ///
    /// let entry = Entry::builder()
    ///     .namespace_id([0; 32].into())
    ///     .subspace_id([1; 32].into())
    ///     .path(path!("/vacation/plan"))
    ///     .timestamp(12345)
    ///     .payload(b"See all the sights!")
    ///     .build().unwrap();
    ///
    /// assert_eq!(*entry.payload_digest(), [
    ///     30, 72, 189, 217, 105, 47, 66, 151,
    ///     107, 162, 70, 193, 110, 66, 169, 91,
    ///     102, 134, 136, 3, 177, 198, 63, 147,
    ///     147, 222, 117, 245, 149, 243, 155, 150,
    /// ].into());
    /// assert_eq!(entry.payload_length(), 19);
    /// ```
    pub fn payload<Payload: AsRef<[u8]>>(&mut self, payload: Payload) -> &mut Self {
        let new = self;

        new.0.payload::<Payload, William3Hasher, [u8; 32]>(payload);

        new
    }

    /// Builds a new `Entry`.
    ///
    /// ## Errors
    ///
    /// If a required field has not been initialized.
    pub fn build(&self) -> Result<Entry, EntryBuilderError> {
        self.0.build().map(Entry)
    }
}

/// The metadata associated with each Willow [Payload](https://willowprotocol.org/specs/data-model/index.html#Payload) string.
///
/// [Entries](https://willowprotocol.org/specs/data-model/index.html#Entry) are the central concept in Willow. In order to make any bytestring of data accessible to Willow, you need to create an Entry describing its metadata. Specifically, an Entry consists of
///
/// - a [namespace_id](https://willowprotocol.org/specs/data-model/index.html#entry_namespace_id) (roughly, this addresses a universe of Willow data, fully independent from all data (i.e., Entries) of different namespace ids) of type [`NamespaceId`],
/// - a [subspace_id](https://willowprotocol.org/specs/data-model/index.html#entry_subspace_id) (roughly, a fully indendent part of a namespace, typically subspaces correspond to individual users) of type [`SubspaceId`],
/// - a [path](https://willowprotocol.org/specs/data-model/index.html#entry_path) (roughly, a file-system-like way of arranging payloads hierarchically within a subspace) of type [`Path`],
/// - a [timestamp](https://willowprotocol.org/specs/data-model/index.html#entry_timestamp) (newer Entries can overwrite certain older Entries),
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
#[derive(Debug, PartialEq, Eq, PartialOrd, Ord, Clone, Hash)]
#[cfg_attr(feature = "dev", derive(Arbitrary))]
#[repr(transparent)]
pub struct Entry(wdm::Entry<MCL, MCC, MPL, NamespaceId, SubspaceId, PayloadDigest>);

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

/// A trait describing the metadata associated with each Willow [Payload](https://willowprotocol.org/specs/data-model/index.html#Payload) string.
///
/// [Entries](https://willowprotocol.org/specs/data-model/index.html#Entry) are the central concept in Willow. In order to make any bytestring of data accessible to Willow, you need to create an Entry describing its metadata. Specifically, an Entry consists of
///
/// - a [namespace_id](https://willowprotocol.org/specs/data-model/index.html#entry_namespace_id) (roughly, this addresses a universe of Willow data, fully independent from all data (i.e., Entries) of different namespace ids) of type `N`,
/// - a [subspace_id](https://willowprotocol.org/specs/data-model/index.html#entry_subspace_id) (roughly, a fully indendent part of a namespace, typically subspaces correspond to individual users) of type `S`,
/// - a [path](https://willowprotocol.org/specs/data-model/index.html#entry_path) (roughly, a file-system-like way of arranging payloads hierarchically within a subspace) of type [`Path`],
/// - a [timestamp](https://willowprotocol.org/specs/data-model/index.html#entry_timestamp) (newer Entries can overwrite certain older Entries),
/// - a [payload_length](https://willowprotocol.org/specs/data-model/index.html#entry_payload_length) (the length of the payload string), and
/// - a [payload_digest](https://willowprotocol.org/specs/data-model/index.html#entry_payload_digest) (a secure hash of the payload string being inserted into Willow).
///
/// This trait can be implemented by all types which provide exactly this information. We use this trait in order to be able to abstract over specific implementations of entries. If you want a concrete type for representing entries, use the [`Entry`] struct.
pub trait Entrylike:
    Keylike + wdm::Entrylike<MCL, MCC, MPL, NamespaceId, SubspaceId, PayloadDigest>
{
    /// Returns the [namespace_id](https://willowprotocol.org/specs/data-model/index.html#entry_namespace_id) of `self`.
    fn namespace_id(&self) -> &NamespaceId;

    /// Returns the [timestamp](https://willowprotocol.org/specs/data-model/index.html#entry_timestamp) of `self`.
    fn timestamp(&self) -> Timestamp;

    /// Returns the [payload_length](https://willowprotocol.org/specs/data-model/index.html#entry_payload_length) of `self`.
    fn payload_length(&self) -> u64;

    /// Returns the [payload_digest](https://willowprotocol.org/specs/data-model/index.html#entry_payload_digest) of `self`.
    fn payload_digest(&self) -> &PayloadDigest;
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

/// Methods for working with [`Entrylikes`](Entrylike).
///
/// This trait is automatically implemented by all types implmenting [`Entrylikes`](Entrylike).
pub trait EntrylikeExt: Entrylike {
    /// Returns whether `self` and `other` describe equal entries.
    ///
    /// # Examples
    ///
    /// ```
    /// use willow25::prelude::*;
    ///
    /// let entry = Entry::builder()
    ///     .namespace_id([0; 32].into())
    ///     .subspace_id([1; 32].into())
    ///     .path(path!(""))
    ///     .timestamp(12345)
    ///     .payload_digest([1; 32].into())
    ///     .payload_length(17)
    ///     .build().unwrap();
    ///
    /// assert!(entry.entry_eq(&entry));
    ///
    /// let changed = Entry::prefilled_builder(&entry).timestamp(999999).build().unwrap();
    /// assert!(!entry.entry_eq(&changed));
    ///
    /// ```
    fn entry_eq<OtherEntry>(&self, other: &OtherEntry) -> bool
    where
        OtherEntry: Entrylike,
    {
        return self.namespace_id() == other.namespace_id()
            && self.subspace_id() == other.subspace_id()
            && self.path() == other.path()
            && self.timestamp() == other.timestamp()
            && self.payload_digest() == other.payload_digest()
            && self.payload_length() == other.payload_length();
    }

    /// Compares `self` to another entry by [timestamp](https://willowprotocol.org/specs/data-model/index.html#entry_timestamp), [payload_digest](https://willowprotocol.org/specs/data-model/index.html#entry_payload_digest) (in case of a tie), and [payload_length](https://willowprotocol.org/specs/data-model/index.html#entry_payload_length) third (in case of yet another tie). See also [`EntrylikeExt::is_newer_than`] and [`EntrylikeExt::is_older_than`].
    ///
    /// Comparing recency is primarily important to determine [which entries overwrite each other](https://willowprotocol.org/specs/data-model/index.html#prefix_pruning); the [`EntrylikeExt::prunes`] method checks for that directly.
    ///
    /// # Examples
    ///
    /// ```
    /// use core::cmp::Ordering;
    /// use willow25::prelude::*;
    ///
    /// let entry = Entry::builder()
    ///     .namespace_id([0; 32].into())
    ///     .subspace_id([1; 32].into())
    ///     .path(path!(""))
    ///     .timestamp(12345)
    ///     .payload_digest([1; 32].into())
    ///     .payload_length(17)
    ///     .build().unwrap();
    ///
    /// assert_eq!(entry.cmp_recency(&entry), Ordering::Equal);
    ///
    /// let lesser_timestamp = Entry::prefilled_builder(&entry).timestamp(5).build().unwrap();
    /// assert_eq!(entry.cmp_recency(&lesser_timestamp), Ordering::Greater);
    ///
    /// let lesser_digest = Entry::prefilled_builder(&entry).payload_digest([0; 32].into()).build().unwrap();
    /// assert_eq!(entry.cmp_recency(&lesser_digest), Ordering::Greater);
    ///
    /// let lesser_length = Entry::prefilled_builder(&entry).payload_length(0).build().unwrap();
    /// assert_eq!(entry.cmp_recency(&lesser_length), Ordering::Greater);
    ///
    /// let greater_timestamp = Entry::prefilled_builder(&entry).timestamp(999999).build().unwrap();
    /// assert_eq!(entry.cmp_recency(&greater_timestamp), Ordering::Less);
    ///
    /// let greater_digest = Entry::prefilled_builder(&entry).payload_digest([2; 32].into()).build().unwrap();
    /// assert_eq!(entry.cmp_recency(&greater_digest), Ordering::Less);
    ///
    /// let greater_length = Entry::prefilled_builder(&entry).payload_length(99).build().unwrap();
    /// assert_eq!(entry.cmp_recency(&greater_length), Ordering::Less);
    /// ```
    ///
    /// [Spec definition](https://willowprotocol.org/specs/data-model/index.html#entry_newer).
    fn cmp_recency<OtherEntry>(&self, other: &OtherEntry) -> Ordering
    where
        OtherEntry: Entrylike,
    {
        self.timestamp().cmp(&other.timestamp()).then_with(|| {
            self.payload_digest()
                .cmp(other.payload_digest())
                .then_with(|| self.payload_length().cmp(&other.payload_length()))
        })
    }

    /// Returns whether this entry is strictly [newer](https://willowprotocol.org/specs/data-model/index.html#entry_newer) than another entry. See also [`EntrylikeExt::cmp_recency`] and [`EntrylikeExt::is_older_than`].
    ///
    /// Comparing recency is primarily important to determine [which entries overwrite each other](https://willowprotocol.org/specs/data-model/index.html#prefix_pruning); the [`EntrylikeExt::prunes`] method checks for that directly.
    ///
    /// # Examples
    ///
    /// ```
    /// use willow25::prelude::*;
    ///
    /// let entry = Entry::builder()
    ///     .namespace_id([0; 32].into())
    ///     .subspace_id([1; 32].into())
    ///     .path(path!(""))
    ///     .timestamp(12345)
    ///     .payload_digest([1; 32].into())
    ///     .payload_length(17)
    ///     .build().unwrap();
    ///
    /// assert!(!entry.is_newer_than(&entry));
    ///
    /// let lesser_timestamp = Entry::prefilled_builder(&entry).timestamp(5).build().unwrap();
    /// assert!(entry.is_newer_than(&lesser_timestamp));
    ///
    /// let lesser_digest = Entry::prefilled_builder(&entry).payload_digest([0; 32].into()).build().unwrap();
    /// assert!(entry.is_newer_than(&lesser_digest));
    ///
    /// let lesser_length = Entry::prefilled_builder(&entry).payload_length(0).build().unwrap();
    /// assert!(entry.is_newer_than(&lesser_length));
    ///
    /// let greater_timestamp = Entry::prefilled_builder(&entry).timestamp(999999).build().unwrap();
    /// assert!(!entry.is_newer_than(&greater_timestamp));
    ///
    /// let greater_digest = Entry::prefilled_builder(&entry).payload_digest([2; 32].into()).build().unwrap();
    /// assert!(!entry.is_newer_than(&greater_digest));
    ///
    /// let greater_length = Entry::prefilled_builder(&entry).payload_length(99).build().unwrap();
    /// assert!(!entry.is_newer_than(&greater_length));
    /// ```
    fn is_newer_than<OtherEntry>(&self, other: &OtherEntry) -> bool
    where
        OtherEntry: Entrylike,
    {
        self.cmp_recency(other) == Ordering::Greater
    }

    /// Returns whether this entry is strictly [older](https://willowprotocol.org/specs/data-model/index.html#entry_newer) than another entry. See also [`EntrylikeExt::cmp_recency`] and [`EntrylikeExt::is_newer_than`].
    ///
    /// Comparing recency is primarily important to determine [which entries overwrite each other](https://willowprotocol.org/specs/data-model/index.html#prefix_pruning); the [`EntrylikeExt::prunes`] method checks for that directly.
    ///
    /// # Examples
    ///
    /// ```
    /// use willow25::prelude::*;
    ///
    /// let entry = Entry::builder()
    ///     .namespace_id([0; 32].into())
    ///     .subspace_id([1; 32].into())
    ///     .path(path!(""))
    ///     .timestamp(12345)
    ///     .payload_digest([1; 32].into())
    ///     .payload_length(17)
    ///     .build().unwrap();
    ///
    /// assert!(!entry.is_older_than(&entry));
    ///
    /// let lesser_timestamp = Entry::prefilled_builder(&entry).timestamp(5).build().unwrap();
    /// assert!(!entry.is_older_than(&lesser_timestamp));
    ///
    /// let lesser_digest = Entry::prefilled_builder(&entry).payload_digest([0; 32].into()).build().unwrap();
    /// assert!(!entry.is_older_than(&lesser_digest));
    ///
    /// let lesser_length = Entry::prefilled_builder(&entry).payload_length(0).build().unwrap();
    /// assert!(!entry.is_older_than(&lesser_length));
    ///
    /// let greater_timestamp = Entry::prefilled_builder(&entry).timestamp(999999).build().unwrap();
    /// assert!(entry.is_older_than(&greater_timestamp));
    ///
    /// let greater_digest = Entry::prefilled_builder(&entry).payload_digest([2; 32].into()).build().unwrap();
    /// assert!(entry.is_older_than(&greater_digest));
    ///
    /// let greater_length = Entry::prefilled_builder(&entry).payload_length(99).build().unwrap();
    /// assert!(entry.is_older_than(&greater_length));
    /// ```
    fn is_older_than<OtherEntry>(&self, other: &OtherEntry) -> bool
    where
        OtherEntry: Entrylike,
    {
        self.cmp_recency(other) == Ordering::Less
    }

    /// Returns whether this entry would [prefix prune](https://willowprotocol.org/specs/data-model/index.html#prefix_pruning) another entry.
    ///
    /// Prefix pruning powers deletion in Willow: whenever a data store would contain two entries, one of which pruens the other, the other is removed from the data store (or never inserted in the first place). Informally speaking, newer entries remove older entries, but only if they are in the same namespace and subspace, and only if the path of the newer entry is a prefix of the path of the older entry.
    ///
    /// More precisely: an entry `e1` prunes an entry `e2` if and only if
    ///
    /// - `e1.namespace_id() == e2.namespace_id()`,
    /// - `e1.subspace_id() == e2.subspace_id()`,
    /// - `e1.path().is_prefix_of(e2.path())`, and
    /// - `e1.is_newer_than(&e2)`.
    ///
    /// This method is the reciprocal of [`EntrylikeExt::is_pruned_by`].
    ///
    /// # Examples
    ///
    ///
    /// ```
    /// use willow25::prelude::*;
    ///
    /// let entry = Entry::builder()
    ///     .namespace_id([0; 32].into())
    ///     .subspace_id([1; 32].into())
    ///     .path(path!("/a/b"))
    ///     .timestamp(12345)
    ///     .payload_digest([1; 32].into())
    ///     .payload_length(17)
    ///     .build().unwrap();
    ///
    /// let newer = Entry::prefilled_builder(&entry).timestamp(99999).build().unwrap();
    /// assert!(!entry.prunes(&newer));
    /// assert!(newer.prunes(&entry));
    ///
    /// let newer_and_prefix = Entry::prefilled_builder(&newer)
    ///     .path(path!("/a")).build().unwrap();
    /// assert!(!entry.prunes(&newer_and_prefix));
    /// assert!(newer_and_prefix.prunes(&entry));
    ///
    /// let newer_and_extension = Entry::prefilled_builder(&newer)
    ///     .path(path!("/a/b/c")).build().unwrap();
    /// assert!(!entry.prunes(&newer_and_extension));
    /// assert!(!newer_and_extension.prunes(&entry));
    ///
    /// let newer_but_unrelated_namespace = Entry::prefilled_builder(&newer)
    ///     .namespace_id([17; 32].into()).build().unwrap();
    /// assert!(!entry.prunes(&newer_but_unrelated_namespace));
    /// assert!(!newer_but_unrelated_namespace.prunes(&entry));
    ///
    /// let newer_but_unrelated_subspace = Entry::prefilled_builder(&newer)
    ///     .subspace_id([3; 32].into()).build().unwrap();
    /// assert!(!entry.prunes(&newer_but_unrelated_subspace));
    /// assert!(!newer_but_unrelated_subspace.prunes(&entry));
    /// # Ok::<(), PathError>(())
    /// ```
    ///
    fn prunes<OtherEntry>(&self, other: &OtherEntry) -> bool
    where
        OtherEntry: Entrylike,
    {
        self.is_newer_than(other)
            && self.namespace_id() == other.namespace_id()
            && self.subspace_id() == other.subspace_id()
            && self.path().is_prefix_of(other.path())
    }

    /// Returns whether this entry would be [prefix pruned](https://willowprotocol.org/specs/data-model/index.html#prefix_pruning) by another entry.
    ///
    /// Prefix pruning powers deletion in Willow: whenever a data store would contain two entries, one of which pruens the other, the other is removed from the data store (or never inserted in the first place). Informally speaking, newer entries remove older entries, but only if they are in the same namespace and subspace, and only if the path of the newer entry is a prefix of the path of the older entry.
    ///
    /// More precisely: an entry `e1` prunes an entry `e2` if and only if
    ///
    /// - `e1.namespace_id() == e2.namespace_id()`,
    /// - `e1.subspace_id() == e2.subspace_id()`,
    /// - `e1.path().is_prefix_of(e2.path())`, and
    /// - `e1.is_newer_than(&e2)`.
    ///
    /// This method is the reciprocal of [`EntrylikeExt::prunes`].
    ///
    /// # Examples
    ///
    ///
    /// ```
    /// use willow25::prelude::*;
    ///
    /// let entry = Entry::builder()
    ///     .namespace_id([0; 32].into())
    ///     .subspace_id([1; 32].into())
    ///     .path(path!("/a/b"))
    ///     .timestamp(12345)
    ///     .payload_digest([1; 32].into())
    ///     .payload_length(17)
    ///     .build().unwrap();
    ///
    /// let newer = Entry::prefilled_builder(&entry).timestamp(99999).build().unwrap();
    /// assert!(entry.is_pruned_by(&newer));
    /// assert!(!newer.is_pruned_by(&entry));
    ///
    /// let newer_and_prefix = Entry::prefilled_builder(&newer)
    ///     .path(path!("/a")).build().unwrap();
    /// assert!(entry.is_pruned_by(&newer_and_prefix));
    /// assert!(!newer_and_prefix.is_pruned_by(&entry));
    ///
    /// let newer_and_extension = Entry::prefilled_builder(&newer)
    ///     .path(path!("/a/b/c")).build().unwrap();
    /// assert!(!entry.is_pruned_by(&newer_and_extension));
    /// assert!(!newer_and_extension.is_pruned_by(&entry));
    ///
    /// let newer_but_unrelated_namespace = Entry::prefilled_builder(&newer)
    ///     .namespace_id([17; 32].into()).build().unwrap();
    /// assert!(!entry.is_pruned_by(&newer_but_unrelated_namespace));
    /// assert!(!newer_but_unrelated_namespace.is_pruned_by(&entry));
    ///
    /// let newer_but_unrelated_subspace = Entry::prefilled_builder(&newer)
    ///     .subspace_id([3; 32].into()).build().unwrap();
    /// assert!(!entry.is_pruned_by(&newer_but_unrelated_subspace));
    /// assert!(!newer_but_unrelated_subspace.is_pruned_by(&entry));
    /// # Ok::<(), PathError>(())
    /// ```
    ///
    fn is_pruned_by<OtherEntry>(&self, other: &OtherEntry) -> bool
    where
        OtherEntry: Entrylike,
        Self: Sized,
    {
        other.prunes(self)
    }
}

impl<E> EntrylikeExt for E where E: Entrylike {}
