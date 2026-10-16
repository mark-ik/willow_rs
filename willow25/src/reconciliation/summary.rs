use super::LengthyAuthorisedEntry;
use crate::prelude::*;
use bab_rs::{Hasher, HasherWrite, WIDTH, William3Digest, William3Hasher};
use ufotofu::codec_prelude::*;

#[derive(Debug, Default, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Fingerprint(William3Digest);

impl Fingerprint {
    pub fn as_bytes(&self) -> &[u8; 32] {
        self.0.as_bytes()
    }

    pub fn combine(&self, rhs: &Self) -> Self {
        let lhs_bytes = self.0.as_bytes();
        let rhs_bytes = rhs.0.as_bytes();
        let mut sum_bytes = [0u8; WIDTH];

        let mut carry = false;
        for i in (0..WIDTH).rev() {
            (sum_bytes[i], carry) = lhs_bytes[i].carrying_add(rhs_bytes[i], carry);
        }

        Fingerprint(sum_bytes.into())
    }

    pub fn combine_in_place(&mut self, other: &Self) {
        let mut carry = false;
        let other_bytes = other.as_bytes();
        let sum_bytes = self.0.as_mut_bytes();
        for i in (0..WIDTH).rev() {
            (sum_bytes[i], carry) = other_bytes[i].carrying_add(sum_bytes[i], carry)
        }
    }

    pub fn neutral() -> Self {
        Self::default()
    }

    pub async fn new(entry: &LengthyAuthorisedEntry) -> Self {
        // TODO: streamline this with ufotofu integrations for (bab) hashers.
        // - re-use the internal buffers of the hasher
        // - simplify this implementation

        let mut hasher = William3Hasher::new();

        let mut buffer = Vec::new();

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

        Self(hasher.finish())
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

#[derive(Debug, Default, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Summary {
    count: u64,
    fingerprint: Fingerprint,
}

impl Summary {
    pub async fn new(entry: &LengthyAuthorisedEntry) -> Self {
        let fingerprint = Fingerprint::new(entry).await;
        Self {
            count: 1,
            fingerprint,
        }
    }

    pub fn combine(&self, other: &Self) -> Self {
        Self {
            count: self.count + other.count,
            fingerprint: self.fingerprint.combine(&other.fingerprint),
        }
    }

    pub fn combine_in_place(&mut self, other: &Self) {
        self.count += other.count;
        self.fingerprint.combine_in_place(&other.fingerprint);
    }

    pub fn neutral() -> Self {
        Self::default()
    }

    pub fn count(&self) -> u64 {
        self.count
    }

    pub fn fingerprint(&self) -> &Fingerprint {
        &self.fingerprint
    }
}
