//! Types to instantiate the willow data model for testing.
//!
//! This module is only available when the `dev` feature is enabled.
//!
//! The types in this module are not cryptographically safe. And they are not flexible enough for real-world usage either. They are meant for testing willow-related code. In particular, they are so unsafe that randomly generating values suffices for testing code paths which for more typical parameter choices would require knowledge of secret keys, for example.
//!
//! Always use `Path<4, 4, 4>` when working with these test parameters (because that is what [`TestAuthorisation`] expects and implements the [`AuthorisationToken`] trait for).

use core::convert::Infallible;

use arbitrary::Arbitrary;

use anyhash::{Hasher, HasherWrite};

use crate::prelude::*;

/// A namespace id for testing.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Arbitrary)]
#[allow(missing_docs)]
pub enum TestNamespace {
    Family,
    Wiki,
    Project,
}

pub use TestNamespace::*;

/// A subspace id for testing.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Arbitrary)]
#[allow(missing_docs)]
pub enum TestSubspace {
    Alfie,
    Betty,
    Gemma,
    Dalton,
}

pub use TestSubspace::*;

/// A payload digest for testing.
///
/// To hash a bytestring, add all its bytes modulo 256, and take the result modulo 4,  mapping to the different values as follows:
///
/// - 0 -> Clubs
/// - 1 -> Diamonds
/// - 2 -> Hearts
/// - 3 -> Spades
///
/// In case you did not notice, **this is not cryptographically secure**.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Arbitrary)]
#[allow(missing_docs)]
pub enum TestDigest {
    Clubs,
    Diamonds,
    Hearts,
    Spades,
}

pub use TestDigest::*;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Arbitrary, Default)]
/// The state for hashing a bytestring into a [`TestDigest`].
pub struct TestDigestHasher(u8);

impl HasherWrite for TestDigestHasher {
    fn write(&mut self, bytes: &[u8]) {
        for byte in bytes {
            self.0 = self.0.wrapping_add(*byte)
        }
    }
}

impl Hasher<TestDigest> for TestDigestHasher {
    fn finish(&self) -> TestDigest {
        match self.0 % 4 {
            0 => TestDigest::Clubs,
            1 => TestDigest::Diamonds,
            2 => TestDigest::Hearts,
            3 => TestDigest::Spades,
            _ => unreachable!(),
        }
    }
}

/// An authorisation token for testing.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Arbitrary)]
#[allow(missing_docs)]
pub enum TestAuthorisation {
    AlfieSignedThis,
    BettySignedThis,
    GemmaSignedThis,
    DaltonSignedThis,
}

pub use TestAuthorisation::*;

impl AuthorisationToken<4, 4, 4, TestNamespace, TestSubspace, TestDigest> for TestAuthorisation {
    type Ingredients = ();

    type CreationError = Infallible;

    fn new_for_entry<E>(
        entry: &E,
        _ingredients: &Self::Ingredients,
    ) -> Result<Self, Self::CreationError>
    where
        E: Entrylike<4, 4, 4, TestNamespace, TestSubspace, TestDigest> + ?Sized,
    {
        match entry.wdm_subspace_id() {
            TestSubspace::Alfie => Ok(TestAuthorisation::AlfieSignedThis),
            TestSubspace::Betty => Ok(TestAuthorisation::BettySignedThis),
            TestSubspace::Gemma => Ok(TestAuthorisation::GemmaSignedThis),
            TestSubspace::Dalton => Ok(TestAuthorisation::DaltonSignedThis),
        }
    }

    fn does_authorise<E>(&self, entry: &E) -> bool
    where
        E: Entrylike<4, 4, 4, TestNamespace, TestSubspace, TestDigest> + ?Sized,
    {
        match entry.wdm_subspace_id() {
            TestSubspace::Alfie => self == &TestAuthorisation::AlfieSignedThis,
            TestSubspace::Betty => self == &TestAuthorisation::BettySignedThis,
            TestSubspace::Gemma => self == &TestAuthorisation::GemmaSignedThis,
            TestSubspace::Dalton => self == &TestAuthorisation::DaltonSignedThis,
        }
    }
}
