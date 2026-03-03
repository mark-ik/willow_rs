//! [Default values](https://willowprotocol.org/specs/willow25/index.html#willow25_defaults) for Willow’25.
//!
//! ```
//! use willow25::defaults::*;
//! use willow25::prelude::*;
//!
//! let namespace = default_namespace_id();
//!
//! let digest = default_payload_digest();
//! assert_eq!(DEFAULT_PAYLOAD_LENGTH, 0);
//!
//! let token = default_authorisation_token();
//! ```

use ed25519_dalek::SigningKey;
use crate::prelude::*;
use crate::authorisation::{WriteCapability, AuthorisationToken};

/// The default namespace (and subspace) ID as bytes, as specified in the [Willow protocol](https://willowprotocol.org/specs/willow25/index.html#willow25_default_namespace_id).
const DEFAULT_NAMESPACE_ID_BYTES: [u8; 32] = [147, 78, 96, 33, 51, 158, 31, 1, 59, 169, 73, 0, 237, 194, 93, 141, 116, 192, 180, 229, 115, 118, 137, 16, 174, 15, 80, 125, 140, 129, 115, 24];

/// The default namespace (and subspace) secret as bytes
const DEFAULT_NAMESPACE_SECRET_BYTES: [u8; 32] = [94, 20, 172, 228, 210, 200, 2, 143, 200, 154, 143, 4, 118, 91, 25, 210, 205, 117, 45, 145, 187, 55, 60, 12, 158, 212, 118, 39, 107, 92, 69, 65];

/// The [default payload digest](https://willowprotocol.org/specs/confidential-sync/index.html#sync_default_payload_digest) as bytes (WILLIAM3 digest of the empty string).
const DEFAULT_PAYLOAD_DIGEST_BYTES: [u8; 32] = [59, 99, 143, 200, 242, 251, 104, 65, 131, 37, 163, 107, 71, 24, 255, 176, 125, 228, 87, 172, 48, 19, 147, 168, 69, 70, 106, 121, 238, 163, 40, 107];

/// Since the default payload digest is the WILLIAM3 digest of the empty string, this constant is 0.
pub const DEFAULT_PAYLOAD_LENGTH: u64 = 0;

#[cfg(feature = "std")]
static DEFAULT_NAMESPACE_ID: std::sync::LazyLock<NamespaceId> = std::sync::LazyLock::new(|| NamespaceId::from_bytes(&DEFAULT_NAMESPACE_ID_BYTES));
#[cfg(feature = "std")]
static DEFAULT_SUBSPACE_ID: std::sync::LazyLock<SubspaceId> = std::sync::LazyLock::new(|| SubspaceId::from_bytes(&DEFAULT_NAMESPACE_ID_BYTES));

#[cfg(feature = "std")]
static DEFAULT_NAMESPACE_SECRET: std::sync::LazyLock<NamespaceSecret> = std::sync::LazyLock::new(|| NamespaceSecret(SigningKey::from_bytes(&DEFAULT_NAMESPACE_SECRET_BYTES)));
#[cfg(feature = "std")]
static DEFAULT_SUBSPACE_SECRET: std::sync::LazyLock<SubspaceSecret> = std::sync::LazyLock::new(|| SubspaceSecret(SigningKey::from_bytes(&DEFAULT_NAMESPACE_SECRET_BYTES)));

#[cfg(feature = "std")]
static DEFAULT_PAYLOAD_DIGEST: std::sync::LazyLock<PayloadDigest> = std::sync::LazyLock::new(|| PayloadDigest::from(DEFAULT_PAYLOAD_DIGEST_BYTES));

#[cfg(feature = "std")]
static DEFAULT_AUTHORISATION_TOKEN: std::sync::LazyLock<AuthorisationToken> = std::sync::LazyLock::new(|| {
    let entry = Entry::builder()
        .namespace_id(DEFAULT_NAMESPACE_ID.clone())
        .subspace_id(DEFAULT_SUBSPACE_ID.clone())
        .path(Path::new())
        .timestamp(0)
        .payload_length(0)
        .payload_digest(DEFAULT_PAYLOAD_DIGEST.clone())
        .build()
        .expect("Default entry should be valid");


    let capability = WriteCapability::new_communal(
        DEFAULT_NAMESPACE_ID.clone(),
        DEFAULT_SUBSPACE_ID.clone(),
    );

    AuthorisationToken::new_for_entry(
        &entry,
        &capability,
        &DEFAULT_SUBSPACE_SECRET,
    )
    .expect("Default authorisation token should be valid")
});

/// Returns the default namespace ID, as specified in the [Willow25 spec](https://willowprotocol.org/specs/willow25/index.html#willow25_default_namespace_id).
pub fn default_namespace_id() -> NamespaceId {
    #[cfg(feature = "std")]
    return DEFAULT_NAMESPACE_ID.clone();

    #[cfg(not(feature = "std"))]
    return NamespaceId::from_bytes(&DEFAULT_NAMESPACE_ID_BYTES);
}

/// Returns the default subspace ID, as specified in the [Willow25 spec](https://willowprotocol.org/specs/willow25/index.html#willow25_default_subspace_id).
pub fn default_subspace_id() -> SubspaceId {
    #[cfg(feature = "std")]
    return DEFAULT_SUBSPACE_ID.clone();

    #[cfg(not(feature = "std"))]
    return SubspaceId::from_bytes(&DEFAULT_NAMESPACE_ID_BYTES);
}

/// Returns the default namespace secret.
pub fn default_namespace_secret() -> NamespaceSecret {
    #[cfg(feature = "std")]
    return DEFAULT_NAMESPACE_SECRET.clone();

    #[cfg(not(feature = "std"))]
    return NamespaceSecret(SigningKey::from_bytes(&DEFAULT_NAMESPACE_SECRET_BYTES));
}

/// Returns the default subspace secret.
pub fn default_subspace_secret() -> SubspaceSecret {
    #[cfg(feature = "std")]
    return DEFAULT_SUBSPACE_SECRET.clone();

    #[cfg(not(feature = "std"))]
    return SubspaceSecret(SigningKey::from_bytes(&DEFAULT_NAMESPACE_SECRET_BYTES));
}

/// Returns the [default authorisation token](https://willowprotocol.org/specs/confidential-sync/index.html#sync_default_authorisation_token).
pub fn default_authorisation_token() -> AuthorisationToken {
    #[cfg(feature = "std")]
    return DEFAULT_AUTHORISATION_TOKEN.clone();

    #[cfg(not(feature = "std"))]
    {
        let namespace_id = NamespaceId::from_bytes(&DEFAULT_NAMESPACE_ID_BYTES);
        let subspace_id = SubspaceId::from_bytes(&DEFAULT_NAMESPACE_ID_BYTES);
        let payload_digest = PayloadDigest::from(DEFAULT_PAYLOAD_DIGEST_BYTES);

        let entry = Entry::builder()
            .namespace_id(namespace_id.clone())
            .subspace_id(subspace_id.clone())
            .path(Path::new())
            .timestamp(0)
            .payload_length(0)
            .payload_digest(payload_digest)
            .build()
            .expect("Default entry should be valid");

        let capability = WriteCapability::new_communal(namespace_id, subspace_id);
        let secret = SubspaceSecret(SigningKey::from_bytes(&DEFAULT_NAMESPACE_SECRET_BYTES));

        AuthorisationToken::new_for_entry(&entry, &capability, &secret)
            .expect("Default authorisation token should be valid")
    }
}

/// Returns the [default payload digest](https://willowprotocol.org/specs/confidential-sync/index.html#sync_default_payload_digest).
pub fn default_payload_digest() -> PayloadDigest {
    #[cfg(feature = "std")]
    return DEFAULT_PAYLOAD_DIGEST.clone();

    #[cfg(not(feature = "std"))]
    return PayloadDigest::from(DEFAULT_PAYLOAD_DIGEST_BYTES);
}
