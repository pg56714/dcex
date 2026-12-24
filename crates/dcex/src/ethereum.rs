//! Ethereum-style hashing and secp256k1 signing, on the RustCrypto `k256` and `sha3` crates.

use k256::ecdsa::{SigningKey, VerifyingKey};
use sha3::{Digest, Keccak256};

use crate::{DcexError, Result};

pub fn keccak256(data: &[u8]) -> [u8; 32] {
    Keccak256::digest(data).into()
}

/// The 65-byte `r || s || recovery id` signature of `digest`: low s, with the RFC 6979 nonce.
pub fn recoverable_sign(digest: &[u8; 32], private_key: &[u8; 32]) -> Result<[u8; 65]> {
    let (signature, recovery_id) = signing_key(private_key)?.sign_prehash_recoverable(digest);
    let mut output = [0u8; 65];
    output[..64].copy_from_slice(&signature.to_bytes());
    output[64] = recovery_id.to_byte();
    Ok(output)
}

/// The EIP-191 `personal_sign` digest: keccak256 of `"\x19Ethereum Signed Message:\n"`, the
/// message length in decimal, and the message.
pub fn personal_message_hash(message: &[u8]) -> [u8; 32] {
    let mut data = format!("\x19Ethereum Signed Message:\n{}", message.len()).into_bytes();
    data.extend_from_slice(message);
    keccak256(&data)
}

/// The 64-byte `r || s` `personal_sign` signature of `message` (low s, without the recovery id).
pub fn personal_sign(message: &[u8], private_key: &[u8; 32]) -> Result<[u8; 64]> {
    let signature = recoverable_sign(&personal_message_hash(message), private_key)?;
    let mut compact = [0u8; 64];
    compact.copy_from_slice(&signature[..64]);
    Ok(compact)
}

/// Fails unless `private_key` is a secp256k1 scalar in `1..n`.
pub fn validate_private_key(private_key: &[u8; 32]) -> Result<()> {
    signing_key(private_key).map(|_| ())
}

fn signing_key(private_key: &[u8; 32]) -> Result<SigningKey> {
    SigningKey::from_slice(private_key).map_err(|_| {
        DcexError::InvalidInput("secp256k1 private key is outside the valid range.".to_string())
    })
}

/// The compressed SEC1 public key of `private_key`: `02` for an even y or `03` for an odd y,
/// then x.
pub fn compressed_public_key(private_key: &[u8; 32]) -> Result<[u8; 33]> {
    let point = signing_key(private_key)?
        .verifying_key()
        .to_sec1_point(true);
    let mut public_key = [0u8; 33];
    public_key.copy_from_slice(point.as_bytes());
    Ok(public_key)
}

/// Whether `public_key` is a compressed SEC1 point on secp256k1: prefix `02` or `03`, x below
/// p, and x³ + 7 a square modulo p.
pub fn is_compressed_public_key(public_key: &[u8; 33]) -> bool {
    matches!(public_key[0], 0x02 | 0x03) && VerifyingKey::from_sec1_bytes(public_key).is_ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    const ORDER: &str = "fffffffffffffffffffffffffffffffebaaedce6af48a03bbfd25e8cd0364141";
    const FIELD_PRIME: &str = "fffffffffffffffffffffffffffffffffffffffffffffffffffffffefffffc2f";

    #[test]
    fn keccak_matches_known_vector() {
        assert_eq!(
            hex::encode(keccak256(b"")),
            "c5d2460186f7233c927e7db2dcc703c0e500b653ca82273b7bfad8045d85a470"
        );
    }

    #[test]
    fn keccak_pads_around_the_block_size() {
        for (length, hash) in [
            (
                135,
                "34367dc248bbd832f4e3e69dfaac2f92638bd0bbd18f2912ba4ef454919cf446",
            ),
            (
                136,
                "a6c4d403279fe3e0af03729caada8374b5ca54d8065329a3ebcaeb4b60aa386e",
            ),
            (
                137,
                "d869f639c7046b4929fc92a4d988a8b22c55fbadb802c0c66ebcd484f1915f39",
            ),
        ] {
            assert_eq!(
                hex::encode(keccak256(&vec![b'a'; length])),
                hash,
                "{length}"
            );
        }
    }

    // The signatures dcex made before it used k256, for keys and digests at their limits.
    #[test]
    fn signatures_at_the_limits_are_unchanged() {
        let bytes = |value: &str| -> [u8; 32] {
            hex::decode(format!("{value:0>64}"))
                .expect("hex")
                .try_into()
                .expect("32 bytes")
        };
        let last_key = "fffffffffffffffffffffffffffffffebaaedce6af48a03bbfd25e8cd0364140";
        let all_ones = "f".repeat(64);
        for (key, digest, signature) in [
            (
                "1",
                "0",
                "a0b37f8fba683cc68f6574cd43b39f0343a50008bf6ccea9d13231d9e7e2e1e4\
                 11edc8d307254296264aebfc3dc76cd8b668373a072fd64665b50000e9fcce5201",
            ),
            (
                "1",
                &all_ones,
                "7cb38cc5712e9e11a767615f6080dbc111c9cdd613eb98999fd92a86bafd4540\
                 7923ca1f4d03471d2866f776ef8a6d3cac099b427331aeb245aa9dafeddcf11500",
            ),
            (
                last_key,
                &all_ones,
                "a7f83b5963eaf5332c633327cc967be8f4166d3f1e0b77f9761d8f4e42211e9a\
                 58aae31be1eb1e496923bbe8ca5e843cfb89f4d986d61d4edfd7d6fc3c9cf62c00",
            ),
            (
                last_key,
                "e2de6a9227e4ba8f9ce1b24f3198533f697ddbefa534640470cd36bf3da08cd9",
                "c005ddf2cce6a2bbb34246a4e08f52401884ccc5d092e1f9781ce5375819568f\
                 100d3ee34aa899164dfc794b689a057d3143109ec1f0a889148e1d9c1c4ddac801",
            ),
        ] {
            assert_eq!(
                hex::encode(recoverable_sign(&bytes(digest), &bytes(key)).expect("signature")),
                signature
            );
        }
        for key in ["0", ORDER, &all_ones] {
            assert!(recoverable_sign(&bytes("1"), &bytes(key)).is_err(), "{key}");
            assert!(validate_private_key(&bytes(key)).is_err(), "{key}");
        }
    }

    // Vectors from eth-account 0.13 / eth-keys (Account.sign_message with encode_defunct).
    const VECTOR_KEY: &str = "4c0883a69102937d6231471b5dbb6204fe5129617082792ae468d01a3f362318";

    fn vector_key() -> [u8; 32] {
        hex::decode(VECTOR_KEY)
            .expect("key")
            .try_into()
            .expect("32 bytes")
    }

    #[test]
    fn personal_sign_matches_eth_account() {
        let message = (0u8..40).collect::<Vec<_>>();
        assert_eq!(
            hex::encode(personal_message_hash(&message)),
            "a852cafd683f10610db547261499025bc928a196cec930bb343c52c37aa08e8d"
        );
        assert_eq!(
            hex::encode(personal_sign(&message, &vector_key()).expect("signature")),
            "023b85e5b8b3bca48e60dcd6086cf98d1f30dc7750d78993bbd840b3732476bd\
             71b366e0b1fa1996195e09e81ef50bb6be342376af349d4a6ad9b47d45262993"
        );
        // The length prefix is the message's own length: "\n15" here.
        assert_eq!(
            hex::encode(personal_sign(b"1767225600:12:3", &vector_key()).expect("signature")),
            "8a01a124c4e712eefb183cde2ab1948c49bc34988d6f854e6bca2f8da3a9ea45\
             40d1d827785ea64f97678722f20274577d25c1a11a576741166f4a27086ae1b9"
        );
    }

    #[test]
    fn compressed_public_keys_match_eth_keys() {
        assert_eq!(
            hex::encode(compressed_public_key(&vector_key()).expect("key")),
            "024e3b81af9c2234cad09d679ce6035ed1392347ce64ce405f5dcd36228a25de6e"
        );
        let mut odd = [0u8; 32];
        odd[31] = 6;
        let odd = compressed_public_key(&odd).expect("key");
        assert_eq!(
            hex::encode(odd),
            "03fff97bd5755eeea420453a14355235d382f6472f8568a18b2f057a1460297556"
        );
        assert!(is_compressed_public_key(&odd));
        assert!(compressed_public_key(&[0u8; 32]).is_err());
        let mut order = [0u8; 32];
        order.copy_from_slice(&hex::decode(ORDER).expect("order"));
        assert!(compressed_public_key(&order).is_err());
    }

    #[test]
    fn compressed_points_are_checked() {
        let key = |prefix: u8, x: &str| {
            let mut key = [0u8; 33];
            key[0] = prefix;
            hex::decode_to_slice(format!("{x:0>64}"), &mut key[1..]).expect("x");
            key
        };
        assert!(is_compressed_public_key(&key(0x02, "1")));
        assert!(is_compressed_public_key(&key(0x03, "1")));
        // x = 0 (the zero key) and x = 5 are off the curve; x = p is out of range.
        assert!(!is_compressed_public_key(&key(0x02, "0")));
        assert!(!is_compressed_public_key(&key(0x02, "5")));
        assert!(!is_compressed_public_key(&key(0x02, FIELD_PRIME)));
        assert!(!is_compressed_public_key(&key(0x04, "1")));
        // SEC1 also has a compact form without the sign of y; Lighter does not use it.
        assert!(!is_compressed_public_key(&key(0x05, "1")));
    }

    #[test]
    fn recoverable_signature_matches_hyperliquid_vector() {
        let digest =
            hex::decode("dec5a4add734140f9c8784a1afb7a23520cb9ff27de78094f2f15d219df2fa52")
                .expect("digest");
        let private_key = [0x11u8; 32];
        let signature =
            recoverable_sign(digest.as_slice().try_into().expect("digest"), &private_key)
                .expect("signature");

        assert_eq!(
            hex::encode(&signature[..32]),
            "193f5e88d621ca384beca6146a4c059b8716d5ad3da0404f6cd36f020fc87671"
        );
        assert_eq!(
            hex::encode(&signature[32..64]),
            "0c3767a2287482caef8a77be7b5c76eac08d9d8fb3080c53033e394bbb35d047"
        );
        assert_eq!(signature[64], 0);
    }
}
