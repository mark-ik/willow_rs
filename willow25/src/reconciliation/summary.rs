use core::borrow::Borrow;

use super::LengthyAuthorisedEntry;
use crate::prelude::*;
use bab_rs::{Hasher, HasherWrite, WIDTH, William3Digest, William3Hasher};
use ufotofu::codec_prelude::*;

/// A hash value which identifies a set of [`LengthyAuthorisedEntries`](LengthyAuthorisedEntry).
///
/// Further explanation of fingerprints is given [in the Willow specification](https://willowprotocol.org/specs/rbsr/index.html#rbsr_parameters),
/// and the [Willow25](https://willowprotocol.org/specs/willow25/#willow25_cs_general) specification gives the parameterisation instantiated here.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(feature = "dev", derive(arbitrary::Arbitrary))]
pub struct Fingerprint(William3Digest);

impl Fingerprint {
    /// Returns the underlying data of `self` as an array of bytes.
    pub fn as_bytes(&self) -> &[u8; 32] {
        self.0.as_bytes()
    }

    /// Computes the [`Fingerprint`] of a single [`LengthyAuthorisedEntry`].
    pub fn new(entry: &LengthyAuthorisedEntry) -> Self {
        // TODO: streamline this with ufotofu integrations for (bab) hashers.
        // - re-use the internal buffers of the hasher
        // - simplify this implementation

        let mut hasher = William3Hasher::new();

        pollster::block_on(async {
            let mut buffer = Vec::with_capacity(
                entry
                    .as_ref()
                    .authorisation_token()
                    .len_of_encoding()
                    .max(entry.as_ref().len_of_encoding()),
            );

            hasher.write(entry.available().to_be_bytes().as_slice());

            let Ok(()) = entry
                .as_ref()
                .authorisation_token()
                .encode(&mut (&mut buffer).into_consumer())
                .await;

            hasher.write(&buffer);

            buffer.clear();

            let Ok(()) = entry
                .as_ref()
                .encode_entry(&mut (&mut buffer).into_consumer())
                .await;

            hasher.write(&buffer);
        });

        Self(hasher.finish())
    }

    /// Iteratively computes a [`Fingerprint`] from a collection of [`LengthyAuthorisedEntries`](LengthyAuthorisedEntry).
    pub fn from_entries<I, E>(entries: I) -> Self
    where
        I: IntoIterator<Item = E>,
        E: Borrow<LengthyAuthorisedEntry>,
    {
        let mut fingerprint = Fingerprint::neutral();

        for entry in entries {
            let new_contribution = Fingerprint::new(entry.borrow());
            fingerprint.combine_in_place(&new_contribution);
        }

        fingerprint
    }
}

impl AsRef<[u8]> for Fingerprint {
    fn as_ref(&self) -> &[u8] {
        self.as_bytes()
    }
}

impl AsRef<[u8; WIDTH]> for Fingerprint {
    fn as_ref(&self) -> &[u8; WIDTH] {
        self.as_bytes()
    }
}

/// The [`Fingerprint`] of some collection of [`LengthyAuthorisedEntries`](LengthyAuthorisedEntry), together with a count of the entries in that collection.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
#[cfg_attr(feature = "dev", derive(arbitrary::Arbitrary))]
pub struct Summary {
    count: u64,
    size: u64,
    fingerprint: Fingerprint,
}

impl Summary {
    /// Creates a summary of a single [`LengthyAuthorisedEntry`].
    pub fn new(entry: &LengthyAuthorisedEntry) -> Self {
        let fingerprint = Fingerprint::new(entry);
        Self {
            count: 1,
            size: entry.payload_length(),
            fingerprint,
        }
    }

    /// Iteratively computes a [`Summary`] from a collection of [`LengthyAuthorisedEntries`](LengthyAuthorisedEntry).
    pub fn from_entries<I, E>(entries: I) -> Self
    where
        I: IntoIterator<Item = E>,
        E: Borrow<LengthyAuthorisedEntry>,
    {
        let mut summary = Summary::neutral();
        for entry in entries {
            summary.combine_in_place(&Summary::new(entry.borrow()));
        }
        summary
    }

    /// Returns the number of [`LengthyAuthorisedEntries`](LengthyAuthorisedEntry) in the collection described by `self`.
    pub fn count(&self) -> u64 {
        self.count
    }

    /// Returns the cumulative [`payload_length`](Entry::payload_length) of the [`LengthyAuthorisedEntries`](LengthyAuthorisedEntry) in the collection
    /// described by `self`.
    pub fn size(&self) -> u64 {
        self.size
    }

    /// Returns the [`Fingerprint`] of the collection of [`LenthyAuthorisedEntries`](LengthyAuthorisedEntry) described by `self`.
    pub fn fingerprint(&self) -> &Fingerprint {
        &self.fingerprint
    }
}

/// A trait describing types whose values form a [monoid](https://en.wikipedia.org/wiki/Monoid) under some [`combine`](Monoid::combine) operation.
pub trait Monoid {
    /// The neutral value in the monoid.
    fn neutral() -> Self;
    /// Returns the resulting value when the monoid operation is applied to `self` and `other`.
    fn combine(&self, other: &Self) -> Self;
    /// Updates the value of `self` to be the result of applying the monoid operation between `self` and `other`.
    fn combine_in_place(&mut self, other: &Self);
    /// Returns the resulting value when every value in the given [`Iterator`] is [`combined`](Monoid::combine)
    /// in sequence.
    fn from_iterator<I, M>(iterator: I) -> Self
    where
        I: IntoIterator<Item = M>,
        M: Borrow<Self>,
        Self: Sized,
    {
        let mut combined = Self::neutral();
        combined.combine_in_place_from_iterator(iterator);
        combined
    }
    /// Updates `self` to be the result of [`combining`](Monoid::combine) every item in the given
    /// [`Iterator`] with `self`, in sequence.
    fn combine_in_place_from_iterator<I, M>(&mut self, iterator: I)
    where
        I: IntoIterator<Item = M>,
        M: Borrow<Self>,
    {
        for value in iterator {
            self.combine_in_place(value.borrow());
        }
    }
}

impl Monoid for Fingerprint {
    /// Performs addition modulo 2<sup>256</sup> between the underlying bytes of `self` and `other`, returning the result as a new [`Fingerprint`].
    fn combine(&self, other: &Self) -> Self {
        let lhs_bytes = self.0.as_bytes();
        let rhs_bytes = other.0.as_bytes();
        let mut sum_bytes = [0u8; WIDTH];

        let mut carry = false;
        for i in (0..WIDTH).rev() {
            (sum_bytes[i], carry) = lhs_bytes[i].carrying_add(rhs_bytes[i], carry);
        }

        Fingerprint(sum_bytes.into())
    }

    fn combine_in_place(&mut self, other: &Self) {
        let mut carry = false;
        let other_bytes = other.as_bytes();
        let sum_bytes = self.0.as_mut_bytes();
        for i in (0..WIDTH).rev() {
            (sum_bytes[i], carry) = other_bytes[i].carrying_add(sum_bytes[i], carry)
        }
    }

    fn neutral() -> Self {
        Self(William3Digest::from([0u8; 32]))
    }
}

impl Monoid for Summary {
    fn combine(&self, other: &Self) -> Self {
        Self {
            count: self.count.saturating_add(other.count),
            size: self.size.saturating_add(other.size),
            fingerprint: self.fingerprint.combine(&other.fingerprint),
        }
    }

    fn combine_in_place(&mut self, other: &Self) {
        self.count = self.count.saturating_add(other.count);
        self.size = self.size.saturating_add(other.size);
        self.fingerprint.combine_in_place(&other.fingerprint);
    }

    fn neutral() -> Self {
        Self {
            count: 0,
            size: 0,
            fingerprint: Fingerprint::neutral(),
        }
    }
}
