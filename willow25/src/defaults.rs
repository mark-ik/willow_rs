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

use ed25519_dalek::{Signature, SECRET_KEY_LENGTH, SIGNATURE_LENGTH, SigningKey};
use crate::prelude::*;
use crate::authorisation::{WriteCapability, AuthorisationToken};
#[cfg(feature = "std")]
use std::sync::LazyLock;

/// The default namespace (and subspace) ID as bytes, as specified in the [Willow protocol](https://willowprotocol.org/specs/willow25/index.html#willow25_default_namespace_id).
const DEFAULT_NAMESPACE_ID_BYTES: [u8; NAMESPACE_ID_WIDTH] = [147, 78, 96, 33, 51, 158, 31, 1, 59, 169, 73, 0, 237, 194, 93, 141, 116, 192, 180, 229, 115, 118, 137, 16, 174, 15, 80, 125, 140, 129, 115, 24];

/// The default namespace (and subspace) secret as bytes
const DEFAULT_NAMESPACE_SECRET_BYTES: [u8; SECRET_KEY_LENGTH] = [94, 20, 172, 228, 210, 200, 2, 143, 200, 154, 143, 4, 118, 91, 25, 210, 205, 117, 45, 145, 187, 55, 60, 12, 158, 212, 118, 39, 107, 92, 69, 65];

/// The [default payload digest](https://willowprotocol.org/specs/confidential-sync/index.html#sync_default_payload_digest) as bytes (WILLIAM3 digest of the empty string).
const DEFAULT_PAYLOAD_DIGEST_BYTES: [u8; PAYLOAD_DIGEST_WIDTH] = [59, 99, 143, 200, 242, 251, 104, 65, 131, 37, 163, 107, 71, 24, 255, 176, 125, 228, 87, 172, 48, 19, 147, 168, 69, 70, 106, 121, 238, 163, 40, 107];

/// Since the default payload digest is the WILLIAM3 digest of the empty string, this constant is 0.
pub const DEFAULT_PAYLOAD_LENGTH: u64 = 0;

/// The [signature](https://willowprotocol.org/specs/meadowcap/index.html#mcat_sig) for the [`default_authorisation_token`] as bytes.
const DEFAULT_AUTHORISATION_TOKEN_SIGNATURE_BYTES: [u8; SIGNATURE_LENGTH] = [149, 102, 47, 26, 70, 113, 114, 184, 62, 108, 253, 99, 43, 252, 101, 159, 127, 61, 86, 248, 177, 195, 52, 183, 27, 177, 171, 79, 4, 66, 175, 75, 179, 71, 242, 237, 58, 151, 136, 166, 205, 102, 219, 6, 227, 87, 33, 155, 39, 237, 251, 112, 146, 95, 149, 84, 49, 246, 154, 78, 67, 190, 145, 0];


fn build_default_authorisation_token() -> AuthorisationToken {
    let capability = WriteCapability::new_communal(
        default_namespace_id(),
        default_subspace_id(),
    );

    AuthorisationToken::new_for_entry(&default_entry(), &capability, &default_subspace_secret())
        .expect("Default authorisation token should be valid")
}


#[cfg(feature = "std")]
static DEFAULT_NAMESPACE_ID: LazyLock<NamespaceId> = LazyLock::new(|| NamespaceId::from_bytes(&DEFAULT_NAMESPACE_ID_BYTES));
#[cfg(feature = "std")]
static DEFAULT_SUBSPACE_ID: LazyLock<SubspaceId> = LazyLock::new(|| SubspaceId::from_bytes(&DEFAULT_NAMESPACE_ID_BYTES));

#[cfg(feature = "std")]
static DEFAULT_NAMESPACE_SECRET: LazyLock<NamespaceSecret> = LazyLock::new(|| NamespaceSecret(SigningKey::from_bytes(&DEFAULT_NAMESPACE_SECRET_BYTES)));
#[cfg(feature = "std")]
static DEFAULT_SUBSPACE_SECRET: LazyLock<SubspaceSecret> = LazyLock::new(|| SubspaceSecret(SigningKey::from_bytes(&DEFAULT_NAMESPACE_SECRET_BYTES)));

#[cfg(feature = "std")]
static DEFAULT_PAYLOAD_DIGEST: LazyLock<PayloadDigest> = LazyLock::new(|| PayloadDigest::from(DEFAULT_PAYLOAD_DIGEST_BYTES));

#[cfg(feature = "std")]
static DEFAULT_AUTHORISATION_TOKEN: LazyLock<AuthorisationToken> = LazyLock::new(build_default_authorisation_token);
#[cfg(feature = "std")]
static DEFAULT_AUTHORISATION_TOKEN_SIGNATURE: LazyLock<Signature> = LazyLock::new(|| Signature::from_bytes(&DEFAULT_AUTHORISATION_TOKEN_SIGNATURE_BYTES));

/// Returns the [default_namespace_id](https://willowprotocol.org/specs/willow25/index.html#willow25_default_namespace_id).
pub fn default_namespace_id() -> NamespaceId {
    if cfg!(feature = "std") {
        DEFAULT_NAMESPACE_ID.clone()
    } else {
        NamespaceId::from_bytes(&DEFAULT_NAMESPACE_ID_BYTES)
    }
}

/// Returns the [default_subspace_id](https://willowprotocol.org/specs/willow25/index.html#willow25_default_subspace_id).
pub fn default_subspace_id() -> SubspaceId {
    if cfg!(feature = "std") {
        DEFAULT_SUBSPACE_ID.clone()
    } else {
        SubspaceId::from_bytes(&DEFAULT_NAMESPACE_ID_BYTES)
    }
}

/// Returns the default namespace secret, i.e. the secret key that corresponds to the [`default_namespace_id`].
pub fn default_namespace_secret() -> NamespaceSecret {
    if cfg!(feature = "std") {
        DEFAULT_NAMESPACE_SECRET.clone()
    } else {
        NamespaceSecret(SigningKey::from_bytes(&DEFAULT_NAMESPACE_SECRET_BYTES))
    }
}

/// Returns the default subspace secret, i.e. the secret key that corresponds to the [`default_subspace_id`].
pub fn default_subspace_secret() -> SubspaceSecret {
    if cfg!(feature = "std") {
        DEFAULT_SUBSPACE_SECRET.clone()
    } else {
        SubspaceSecret(SigningKey::from_bytes(&DEFAULT_NAMESPACE_SECRET_BYTES))
    }
}

/// Returns the [default_authorisation_token](https://willowprotocol.org/specs/confidential-sync/index.html#sync_default_authorisation_token).
pub fn default_authorisation_token() -> AuthorisationToken {
    if cfg!(feature = "std") {
        DEFAULT_AUTHORISATION_TOKEN.clone()
    } else {
        build_default_authorisation_token()
    }
}

/// Returns the [signature](https://willowprotocol.org/specs/meadowcap/index.html#mcat_sig) for the [`default_authorisation_token`].
///
/// ```
/// use willow25::defaults::{default_authorisation_token, default_authorisation_token_signature};
///
/// let token = default_authorisation_token();
/// let token_signature: ed25519_dalek::Signature = token.signature().clone().into();
///
/// assert_eq!(default_authorisation_token_signature(), token_signature.into());
/// ```
pub fn default_authorisation_token_signature() -> Signature {
    if cfg!(feature = "std") {
        *DEFAULT_AUTHORISATION_TOKEN_SIGNATURE
    } else {
        Signature::from_bytes(&DEFAULT_AUTHORISATION_TOKEN_SIGNATURE_BYTES)
    }
}

/// Returns the [default_payload_digest](https://willowprotocol.org/specs/confidential-sync/index.html#sync_default_payload_digest).
pub fn default_payload_digest() -> PayloadDigest {
    if cfg!(feature = "std") {
        DEFAULT_PAYLOAD_DIGEST.clone()
    } else {
        PayloadDigest::from(DEFAULT_PAYLOAD_DIGEST_BYTES)
    }
}

/// Returns the [default_entry](https://willowprotocol.org/misc-definitions/index.html#default_entry).
pub fn default_entry() -> Entry {
    Entry::builder()
        .default_namespace_id()
        .default_subspace_id()
        .path(Path::new())
        .timestamp(0)
        .default_payload()
        .build()
        .expect("Default entry should be valid")
}
