use crate::prelude::*;

/// An [`AuthorisedEntry`], annotated with the number of contiguous bytes from the start of of its payload that are currently available to a peer.
///
/// Values of this type are used to determine what data peers must transmit to [reconcile](https://willowprotocol.org/specs/rbsr/index.html#LengthyAuthorisedEntry) their [stores](Store).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LengthyAuthorisedEntry {
    entry: AuthorisedEntry,
    available: u64,
}

impl LengthyAuthorisedEntry {
    /// Returns a reference to the [`Entry`] represented by `self`.
    pub fn entry(&self) -> &Entry {
        self.entry.entry()
    }

    /// Returns a reference to the [`AuthorisationToken`] authorising `self`.
    pub fn authorisation_token(&self) -> &AuthorisationToken {
        self.entry.authorisation_token()
    }

    /// Returns the number of available bytes of the payload of `self`.
    pub fn available(&self) -> u64 {
        self.available
    }

    /// Splits `self` into the entry, authorisation token, and available byte count of which it is comprised.
    pub fn into_parts(self) -> (Entry, AuthorisationToken, u64) {
        let available = self.available;
        let (entry, auth) = self.entry.into_parts();
        (entry, auth, available)
    }

    /// Constructs a new [`LengthyAuthorisedEntry`] from an [`AuthorisedEntry`] and the length of its available payload.
    pub fn new(entry: AuthorisedEntry, available: u64) -> Self {
        Self { entry, available }
    }

    /// Sets the count of available payload bytes to the provided value.
    pub fn update_availability(&mut self, new_availability: u64) {
        // Maybe this should be pub(crate)
        self.available = new_availability
    }
}

impl AsRef<AuthorisedEntry> for LengthyAuthorisedEntry {
    fn as_ref(&self) -> &AuthorisedEntry {
        &self.entry
    }
}

impl Keylike for LengthyAuthorisedEntry {
    fn subspace_id(&self) -> &SubspaceId {
        self.as_ref().subspace_id()
    }

    fn path(&self) -> &Path {
        self.as_ref().path()
    }
}

impl Coordinatelike for LengthyAuthorisedEntry {
    fn timestamp(&self) -> Timestamp {
        self.as_ref().timestamp()
    }
}

impl Namespaced for LengthyAuthorisedEntry {
    fn namespace_id(&self) -> &NamespaceId {
        self.as_ref().namespace_id()
    }
}

impl Entrylike for LengthyAuthorisedEntry {
    fn payload_length(&self) -> u64 {
        self.as_ref().payload_length()
    }

    fn payload_digest(&self) -> &PayloadDigest {
        self.as_ref().payload_digest()
    }
}
