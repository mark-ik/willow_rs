use arbitrary::Arbitrary;
use bab_rs::William3Digest;
use ed25519_dalek::SigningKey;
use willow25::prelude::*;

/// This module provides utilities for selecting namespaces and subspaces out of only a small pool of possible values, to make it more likely to trigger interesting test cases when fuzzing.
pub static FAMILY_SK: [u8; 32] = [10; 32];
pub static FAMILY_PK: [u8; NAMESPACE_ID_WIDTH] = [
    67, 167, 46, 113, 68, 1, 118, 45, 246, 107, 104, 194, 109, 251, 223, 38, 130, 170, 236, 159,
    36, 116, 236, 164, 97, 62, 66, 74, 15, 186, 253, 60,
];

pub static WIKI_SK: [u8; 32] = [20; 32];
pub static WIKI_PK: [u8; NAMESPACE_ID_WIDTH] = [
    32, 130, 139, 245, 197, 189, 202, 203, 104, 72, 99, 51, 108, 32, 47, 181, 89, 157, 164, 139,
    229, 89, 102, 21, 116, 33, 112, 112, 91, 236, 169, 247,
];

pub static PROJECT_SK: [u8; 32] = [30; 32];
pub static PROJECT_PK: [u8; NAMESPACE_ID_WIDTH] = [
    172, 219, 14, 41, 116, 63, 12, 203, 134, 134, 208, 161, 4, 203, 150, 224, 90, 190, 254, 193,
    83, 135, 101, 231, 89, 88, 105, 247, 220, 140, 73, 170,
];

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Arbitrary)]
#[allow(missing_docs)]
pub enum TestNamespace {
    Family,
    Wiki,
    Project,
}

impl TestNamespace {
    pub fn id(&self) -> NamespaceId {
        match self {
            TestNamespace::Family => NamespaceId::from_bytes(&FAMILY_PK),
            TestNamespace::Wiki => NamespaceId::from_bytes(&WIKI_PK),
            TestNamespace::Project => NamespaceId::from_bytes(&PROJECT_PK),
        }
    }

    pub fn secret(&self) -> NamespaceSecret {
        match self {
            TestNamespace::Family => NamespaceSecret::from(SigningKey::from_bytes(&FAMILY_SK)),
            TestNamespace::Wiki => NamespaceSecret::from(SigningKey::from_bytes(&WIKI_SK)),
            TestNamespace::Project => NamespaceSecret::from(SigningKey::from_bytes(&PROJECT_SK)),
        }
    }
}

pub static ALFIE_SK: [u8; 32] = [1; 32];
pub static ALFIE_PK: [u8; SUBSPACE_ID_WIDTH] = [
    138, 136, 227, 221, 116, 9, 241, 149, 253, 82, 219, 45, 60, 186, 93, 114, 202, 103, 9, 191, 29,
    148, 18, 27, 243, 116, 136, 1, 180, 15, 111, 92,
];

pub static BETTY_SK: [u8; 32] = [2; 32];
pub static BETTY_PK: [u8; SUBSPACE_ID_WIDTH] = [
    129, 57, 119, 14, 168, 125, 23, 95, 86, 163, 84, 102, 195, 76, 126, 204, 203, 141, 138, 145,
    180, 238, 55, 162, 93, 246, 15, 91, 143, 201, 179, 148,
];

pub static GEMMA_SK: [u8; 32] = [3; 32];
pub static GEMMA_PK: [u8; SUBSPACE_ID_WIDTH] = [
    237, 73, 40, 198, 40, 209, 194, 198, 234, 233, 3, 56, 144, 89, 149, 97, 41, 89, 39, 58, 92, 99,
    249, 54, 54, 193, 70, 20, 172, 135, 55, 209,
];

pub static DALTON_SK: [u8; 32] = [4; 32];
pub static DALTON_PK: [u8; SUBSPACE_ID_WIDTH] = [
    202, 147, 172, 23, 5, 24, 112, 113, 214, 123, 131, 199, 255, 14, 254, 129, 8, 232, 236, 69, 48,
    87, 93, 119, 38, 135, 147, 51, 219, 218, 190, 124,
];

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Arbitrary)]
#[allow(missing_docs)]
pub enum TestSubspace {
    Alfie,
    Betty,
    Gemma,
    Dalton,
}

impl TestSubspace {
    pub fn id(&self) -> SubspaceId {
        match self {
            TestSubspace::Alfie => SubspaceId::from_bytes(&ALFIE_PK),
            TestSubspace::Betty => SubspaceId::from_bytes(&BETTY_PK),
            TestSubspace::Gemma => SubspaceId::from_bytes(&GEMMA_PK),
            TestSubspace::Dalton => SubspaceId::from_bytes(&DALTON_PK),
        }
    }

    pub fn secret(&self) -> SubspaceSecret {
        match self {
            TestSubspace::Alfie => SubspaceSecret::from(SigningKey::from_bytes(&ALFIE_SK)),
            TestSubspace::Betty => SubspaceSecret::from(SigningKey::from_bytes(&BETTY_SK)),
            TestSubspace::Gemma => SubspaceSecret::from(SigningKey::from_bytes(&GEMMA_SK)),
            TestSubspace::Dalton => SubspaceSecret::from(SigningKey::from_bytes(&DALTON_SK)),
        }
    }
}

pub fn write_cap(namespace: &TestNamespace, subspace_id: &SubspaceId) -> WriteCapability {
    if namespace.id().is_communal() {
        WriteCapability::new_communal(namespace.id(), subspace_id.clone())
    } else {
        WriteCapability::new_owned(&namespace.secret(), subspace_id.clone())
    }
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Arbitrary)]
#[allow(missing_docs)]
pub enum TestPayload {
    A,
    B,
    C,
    Arbitrary(Box<[u8]>),
}

impl TestPayload {
    pub fn digest(&self) -> PayloadDigest {
        let mut digest = William3Digest::from([0; 32]);

        match self {
            TestPayload::A => bab_rs::batch_hash(&[0], &mut digest),
            TestPayload::B => bab_rs::batch_hash(&[0, 1], &mut digest),
            TestPayload::C => bab_rs::batch_hash(&[0, 1, 2], &mut digest),
            TestPayload::Arbitrary(data) => bab_rs::batch_hash(&data[..], &mut digest),
        }

        // digest.as_bytes().into()
        digest.into()
    }

    pub fn data(self) -> Box<[u8]> {
        match self {
            TestPayload::A => vec![0].into_boxed_slice(),
            TestPayload::B => vec![0, 1].into_boxed_slice(),
            TestPayload::C => vec![0, 1, 2].into_boxed_slice(),
            TestPayload::Arbitrary(data) => data,
        }
    }

    pub fn len(&self) -> u64 {
        match self {
            TestPayload::A => 1,
            TestPayload::B => 2,
            TestPayload::C => 3,
            TestPayload::Arbitrary(data) => data.len() as u64,
        }
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
}
