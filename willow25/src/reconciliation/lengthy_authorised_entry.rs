use crate::prelude::*;

/// An [Entry], annotated with the number of
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LengthyAuthorisedEntry {
    entry: AuthorisedEntry,
    available: u64,
}

impl LengthyAuthorisedEntry {
    pub fn entry(&self) -> &Entry {
        self.entry.entry()
    }

    pub fn authorisation_token(&self) -> &AuthorisationToken {
        self.entry.authorisation_token()
    }

    pub fn available(&self) -> u64 {
        self.available
    }

    pub fn into_parts(self) -> (Entry, AuthorisationToken, u64) {
        let available = self.available;
        let (entry, auth) = self.entry.into_parts();
        (entry, auth, available)
    }

    pub fn new(entry: AuthorisedEntry, available: u64) -> Self {
        Self { entry, available }
    }

    pub fn update_availability(&mut self, new_availability: u64) {
        self.available = new_availability
    }
}

impl AsRef<AuthorisedEntry> for LengthyAuthorisedEntry {
    fn as_ref(&self) -> &AuthorisedEntry {
        &self.entry
    }
}
