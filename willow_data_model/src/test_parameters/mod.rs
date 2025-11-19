//! Types to instantiate the willow data model for testing.
//!
//! This module is only available when the `dev` feature is enabled.
//!
//! The types in this module are not cryptographically safe. And they are not flexible enough for real-world usage either. They are meant for testing willow-related code. In particular, they are so unsafe that randomly generating values suffices for testing code paths which for more typical parameter choices would require knowledge of secret keys, for example.
//!
//! Always use `Path<4, 4, 4>` when working with these test parameters (because that is what [`TestSubspaceSignature`] expects and implements the [`AuthorisationToken`] trait for).

use core::convert::Infallible;

use arbitrary::Arbitrary;

use anyhash::{Hasher, HasherWrite};

use signature::{Keypair, Signer, Verifier};
use ufotofu::codec_prelude::*;

use crate::prelude::*;

/// A namespace id for testing.
///
/// Serves as a "public key" corresopnding to a [`TestNamespaceSecret`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Arbitrary)]
#[allow(missing_docs)]
pub enum TestNamespace {
    Family,
    Wiki,
    Project,
}

pub use TestNamespace::*;

impl Encodable for TestNamespace {
    async fn encode<C>(&self, consumer: &mut C) -> Result<(), C::Error>
    where
        C: BulkConsumer<Item = u8> + ?Sized,
    {
        match self {
            Family => consumer.consume_item(0).await,
            Wiki => consumer.consume_item(1).await,
            Project => consumer.consume_item(2).await,
        }
    }
}

impl EncodableKnownLength for TestNamespace {
    fn len_of_encoding(&self) -> usize {
        1
    }
}

impl Decodable for TestNamespace {
    type ErrorReason = Blame;

    async fn decode<P>(
        producer: &mut P,
    ) -> Result<Self, DecodeError<P::Final, P::Error, Self::ErrorReason>>
    where
        P: BulkProducer<Item = u8> + ?Sized,
        Self: Sized,
    {
        let byte = producer.produce_item().await?;

        match byte {
            0 => Ok(Family),
            1 => Ok(Wiki),
            2 => Ok(Project),
            _ => Err(DecodeError::Other(Blame::TheirFault)),
        }
    }
}

impl DecodableCanonic for TestNamespace {
    type ErrorCanonic = Blame;

    async fn decode_canonic<P>(
        producer: &mut P,
    ) -> Result<Self, DecodeError<P::Final, P::Error, Self::ErrorCanonic>>
    where
        P: BulkProducer<Item = u8> + ?Sized,
        Self: Sized,
    {
        Self::decode(producer).await
    }
}

impl Verifier<TestNamespaceSignature> for TestNamespace {
    fn verify(
        &self,
        _msg: &[u8],
        signature: &TestNamespaceSignature,
    ) -> Result<(), signature::Error> {
        match (self, signature) {
            (Family, FamilySignature) => Ok(()),
            (Wiki, WikiSignature) => Ok(()),
            (Project, ProjectSignature) => Ok(()),
            _ => Err(signature::Error::new()),
        }
    }
}

/// A "private key" corresponding to a namespace, used for issuing [`TestNamespaceSignature`]s.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Arbitrary)]
#[allow(missing_docs)]
pub enum TestNamespaceSecret {
    FamilySecret,
    WikiSecret,
    ProjectSecret,
}

pub use TestNamespaceSecret::*;

impl Signer<TestNamespaceSignature> for TestNamespaceSecret {
    fn try_sign(&self, _msg: &[u8]) -> Result<TestNamespaceSignature, signature::Error> {
        Ok(match self {
            FamilySecret => FamilySignature,
            WikiSecret => WikiSignature,
            ProjectSecret => ProjectSignature,
        })
    }
}

impl Keypair for TestNamespaceSecret {
    type VerifyingKey = TestNamespace;

    fn verifying_key(&self) -> Self::VerifyingKey {
        match self {
            FamilySecret => Family,
            WikiSecret => Wiki,
            ProjectSecret => Project,
        }
    }
}

/// A "signature" issued by a [`TestNamespaceSecret`].
///
/// The signing process ignores the actual details of the payload.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Arbitrary)]
#[allow(missing_docs)]
pub enum TestNamespaceSignature {
    FamilySignature,
    WikiSignature,
    ProjectSignature,
}

pub use TestNamespaceSignature::*;

impl Encodable for TestNamespaceSignature {
    async fn encode<C>(&self, consumer: &mut C) -> Result<(), C::Error>
    where
        C: BulkConsumer<Item = u8> + ?Sized,
    {
        match self {
            FamilySignature => consumer.consume_item(0).await,
            WikiSignature => consumer.consume_item(1).await,
            ProjectSignature => consumer.consume_item(2).await,
        }
    }
}

impl EncodableKnownLength for TestNamespaceSignature {
    fn len_of_encoding(&self) -> usize {
        1
    }
}

impl Decodable for TestNamespaceSignature {
    type ErrorReason = Blame;

    async fn decode<P>(
        producer: &mut P,
    ) -> Result<Self, DecodeError<P::Final, P::Error, Self::ErrorReason>>
    where
        P: BulkProducer<Item = u8> + ?Sized,
        Self: Sized,
    {
        let byte = producer.produce_item().await?;

        match byte {
            0 => Ok(FamilySignature),
            1 => Ok(WikiSignature),
            2 => Ok(ProjectSignature),
            _ => Err(DecodeError::Other(Blame::TheirFault)),
        }
    }
}

impl DecodableCanonic for TestNamespaceSignature {
    type ErrorCanonic = Blame;

    async fn decode_canonic<P>(
        producer: &mut P,
    ) -> Result<Self, DecodeError<P::Final, P::Error, Self::ErrorCanonic>>
    where
        P: BulkProducer<Item = u8> + ?Sized,
        Self: Sized,
    {
        Self::decode(producer).await
    }
}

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

impl Encodable for TestSubspace {
    async fn encode<C>(&self, consumer: &mut C) -> Result<(), C::Error>
    where
        C: BulkConsumer<Item = u8> + ?Sized,
    {
        match self {
            Alfie => consumer.consume_item(0).await,
            Betty => consumer.consume_item(1).await,
            Gemma => consumer.consume_item(2).await,
            Dalton => consumer.consume_item(3).await,
        }
    }
}

impl EncodableKnownLength for TestSubspace {
    fn len_of_encoding(&self) -> usize {
        1
    }
}

impl Decodable for TestSubspace {
    type ErrorReason = Blame;

    async fn decode<P>(
        producer: &mut P,
    ) -> Result<Self, DecodeError<P::Final, P::Error, Self::ErrorReason>>
    where
        P: BulkProducer<Item = u8> + ?Sized,
        Self: Sized,
    {
        let byte = producer.produce_item().await?;

        match byte {
            0 => Ok(Alfie),
            1 => Ok(Betty),
            2 => Ok(Gemma),
            3 => Ok(Dalton),
            _ => Err(DecodeError::Other(Blame::TheirFault)),
        }
    }
}

impl DecodableCanonic for TestSubspace {
    type ErrorCanonic = Blame;

    async fn decode_canonic<P>(
        producer: &mut P,
    ) -> Result<Self, DecodeError<P::Final, P::Error, Self::ErrorCanonic>>
    where
        P: BulkProducer<Item = u8> + ?Sized,
        Self: Sized,
    {
        Self::decode(producer).await
    }
}

/// A "private key" corresponding to a subspace, used for issuing [`TestSubspaceSignature`]s.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Arbitrary)]
#[allow(missing_docs)]
pub enum TestSubspaceSecret {
    AlfieSecret,
    BettySecret,
    GemmaSecret,
    DaltonSecret,
}

pub use TestSubspaceSecret::*;

impl Signer<TestSubspaceSignature> for TestSubspaceSecret {
    fn try_sign(&self, _msg: &[u8]) -> Result<TestSubspaceSignature, signature::Error> {
        Ok(match self {
            AlfieSecret => AlfieSignature,
            BettySecret => BettySignature,
            GemmaSecret => GemmaSignature,
            DaltonSecret => DaltonSignature,
        })
    }
}

impl Keypair for TestSubspaceSecret {
    type VerifyingKey = TestSubspace;

    fn verifying_key(&self) -> Self::VerifyingKey {
        match self {
            AlfieSecret => Alfie,
            BettySecret => Betty,
            GemmaSecret => Gemma,
            DaltonSecret => Dalton,
        }
    }
}

/// A "signature" issued by a [`TestSubspacespaceSecret`]. Implements [`AuthorisationToken`].
///
/// The signing process ignores the actual details of the payload.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Arbitrary)]
#[allow(missing_docs)]
pub enum TestSubspaceSignature {
    AlfieSignature,
    BettySignature,
    GemmaSignature,
    DaltonSignature,
}

pub use TestSubspaceSignature::*;

impl Encodable for TestSubspaceSignature {
    async fn encode<C>(&self, consumer: &mut C) -> Result<(), C::Error>
    where
        C: BulkConsumer<Item = u8> + ?Sized,
    {
        match self {
            AlfieSignature => consumer.consume_item(0).await,
            BettySignature => consumer.consume_item(1).await,
            GemmaSignature => consumer.consume_item(2).await,
            DaltonSignature => consumer.consume_item(3).await,
        }
    }
}

impl EncodableKnownLength for TestSubspaceSignature {
    fn len_of_encoding(&self) -> usize {
        1
    }
}

impl Decodable for TestSubspaceSignature {
    type ErrorReason = Blame;

    async fn decode<P>(
        producer: &mut P,
    ) -> Result<Self, DecodeError<P::Final, P::Error, Self::ErrorReason>>
    where
        P: BulkProducer<Item = u8> + ?Sized,
        Self: Sized,
    {
        let byte = producer.produce_item().await?;

        match byte {
            0 => Ok(AlfieSignature),
            1 => Ok(BettySignature),
            2 => Ok(GemmaSignature),
            3 => Ok(DaltonSignature),
            _ => Err(DecodeError::Other(Blame::TheirFault)),
        }
    }
}

impl DecodableCanonic for TestSubspaceSignature {
    type ErrorCanonic = Blame;

    async fn decode_canonic<P>(
        producer: &mut P,
    ) -> Result<Self, DecodeError<P::Final, P::Error, Self::ErrorCanonic>>
    where
        P: BulkProducer<Item = u8> + ?Sized,
        Self: Sized,
    {
        Self::decode(producer).await
    }
}

impl AuthorisationToken<4, 4, 4, TestNamespace, TestSubspace, TestDigest>
    for TestSubspaceSignature
{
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
            TestSubspace::Alfie => Ok(TestSubspaceSignature::AlfieSignature),
            TestSubspace::Betty => Ok(TestSubspaceSignature::BettySignature),
            TestSubspace::Gemma => Ok(TestSubspaceSignature::GemmaSignature),
            TestSubspace::Dalton => Ok(TestSubspaceSignature::DaltonSignature),
        }
    }

    fn does_authorise<E>(&self, entry: &E) -> bool
    where
        E: Entrylike<4, 4, 4, TestNamespace, TestSubspace, TestDigest> + ?Sized,
    {
        match entry.wdm_subspace_id() {
            TestSubspace::Alfie => self == &TestSubspaceSignature::AlfieSignature,
            TestSubspace::Betty => self == &TestSubspaceSignature::BettySignature,
            TestSubspace::Gemma => self == &TestSubspaceSignature::GemmaSignature,
            TestSubspace::Dalton => self == &TestSubspaceSignature::DaltonSignature,
        }
    }
}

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

impl Encodable for TestDigest {
    async fn encode<C>(&self, consumer: &mut C) -> Result<(), C::Error>
    where
        C: BulkConsumer<Item = u8> + ?Sized,
    {
        match self {
            Clubs => consumer.consume_item(0).await,
            Diamonds => consumer.consume_item(1).await,
            Hearts => consumer.consume_item(2).await,
            Spades => consumer.consume_item(3).await,
        }
    }
}

impl EncodableKnownLength for TestDigest {
    fn len_of_encoding(&self) -> usize {
        1
    }
}

impl Decodable for TestDigest {
    type ErrorReason = Blame;

    async fn decode<P>(
        producer: &mut P,
    ) -> Result<Self, DecodeError<P::Final, P::Error, Self::ErrorReason>>
    where
        P: BulkProducer<Item = u8> + ?Sized,
        Self: Sized,
    {
        let byte = producer.produce_item().await?;

        match byte {
            0 => Ok(Clubs),
            1 => Ok(Diamonds),
            2 => Ok(Hearts),
            3 => Ok(Spades),
            _ => Err(DecodeError::Other(Blame::TheirFault)),
        }
    }
}

impl DecodableCanonic for TestDigest {
    type ErrorCanonic = Blame;

    async fn decode_canonic<P>(
        producer: &mut P,
    ) -> Result<Self, DecodeError<P::Final, P::Error, Self::ErrorCanonic>>
    where
        P: BulkProducer<Item = u8> + ?Sized,
        Self: Sized,
    {
        Self::decode(producer).await
    }
}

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
