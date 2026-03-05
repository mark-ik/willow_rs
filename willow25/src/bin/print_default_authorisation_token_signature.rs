//! Computes and prints the signature for the [`default_authorisation_token`].
use ed25519_dalek::{SIGNATURE_LENGTH, Signature};
use willow25::defaults::default_authorisation_token;

fn main() {
    let token = default_authorisation_token();
    let signature = token.signature().clone();
    let inner: Signature = signature.into();
    let bytes: [u8; SIGNATURE_LENGTH] = inner.to_bytes();
    println!("{:?}", bytes);
}
