//! Encryption and decryption of a message.
//!
//! Upstream: none

use base64::Engine as _;
use base64::alphabet::URL_SAFE;
use base64::engine::DecodePaddingMode;
use base64::engine::general_purpose::{GeneralPurpose, GeneralPurposeConfig};
use blake2::Blake2bMac;
use blake2::digest::consts::{U32, U64};
use blake2::digest::{KeyInit, Mac};
use chacha20::XChaCha20;
use chacha20::cipher::{KeyIvInit as _, StreamCipher as _};
use zeroize::Zeroizing;

use crate::{EncryptionKey, Error};

const SALT_LENGTH: usize = 32;
const NONCE_LENGTH: usize = 24;
const HASH_LENGTH: usize = 64;

/// The version of new messages, and those that can be read.
const VERSION: [u8; 4] = [0x31, 0x42, 0x05, 0x01];
const VERSIONS: [[u8; 4]; 2] = [[0x31, 0x42, 0x05, 0x00], VERSION];

const FOR_ENCRYPTION: &[u8] = b"Halite|EncryptionKey";
const FOR_AUTHENTICATION: &[u8] = b"AuthenticationKeyFor_|Halite";

const BASE64: GeneralPurpose = GeneralPurpose::new(
    &URL_SAFE,
    GeneralPurposeConfig::new().with_decode_padding_mode(DecodePaddingMode::Indifferent),
);

/// Encrypts `text`.
///
/// # Errors
///
/// [`Error::Random`] when the system gives no random bytes.
pub fn encrypt(text: &[u8], key: &EncryptionKey) -> Result<String, Error> {
    let mut salt = [0; SALT_LENGTH];
    let mut nonce = [0; NONCE_LENGTH];
    getrandom::fill(&mut salt).map_err(|_| Error::Random)?;
    getrandom::fill(&mut nonce).map_err(|_| Error::Random)?;
    let mut encrypted = text.to_vec();
    let hash = Parts {
        version: VERSION,
        salt,
        nonce,
    }
    .encrypt(&mut encrypted, key);
    let bytes = [&VERSION[..], &salt, &nonce, &encrypted, &hash].concat();
    Ok(BASE64.encode(bytes))
}

/// The text of `message`.
///
/// # Errors
///
/// [`Error::Encoding`], [`Error::TooShort`], [`Error::Version`] or
/// [`Error::Authentication`] for a wrong message or the wrong key.
pub fn decrypt(message: &[u8], key: &EncryptionKey) -> Result<Zeroizing<Vec<u8>>, Error> {
    let bytes = BASE64.decode(message).map_err(|_| Error::Encoding)?;
    let (&version, rest) = bytes.split_first_chunk().ok_or(Error::TooShort)?;
    let (&salt, rest) = rest.split_first_chunk().ok_or(Error::TooShort)?;
    let (&nonce, rest) = rest.split_first_chunk().ok_or(Error::TooShort)?;
    let (encrypted, hash) = rest
        .split_last_chunk::<HASH_LENGTH>()
        .ok_or(Error::TooShort)?;
    if !VERSIONS.contains(&version) {
        return Err(Error::Version);
    }
    let parts = Parts {
        version,
        salt,
        nonce,
    };
    parts
        .authentication(encrypted, key)
        .verify_slice(hash)
        .map_err(|_| Error::Authentication)?;
    let mut text = Zeroizing::new(encrypted.to_vec());
    parts.apply_cipher(&mut text, key);
    Ok(text)
}

/// The parts of a message before its text.
struct Parts {
    version: [u8; 4],
    salt: [u8; SALT_LENGTH],
    nonce: [u8; NONCE_LENGTH],
}

impl Parts {
    /// Encrypts `text` in its place, and gives the hash of the message.
    fn encrypt(&self, text: &mut [u8], key: &EncryptionKey) -> [u8; HASH_LENGTH] {
        self.apply_cipher(text, key);
        self.authentication(text, key)
            .finalize()
            .into_bytes()
            .into()
    }

    /// Encrypts or decrypts `text` in its place.
    fn apply_cipher(&self, text: &mut [u8], key: &EncryptionKey) {
        let key = self.derive_key(key, FOR_ENCRYPTION);
        XChaCha20::new(&(*key).into(), &self.nonce.into()).apply_keystream(text);
    }

    /// The keyed hash of the message: the number of its parts, then the
    /// length and the bytes of each part. The part before the last one is
    /// the additional data, which a message of the shop does not have.
    fn authentication(&self, encrypted: &[u8], key: &EncryptionKey) -> Blake2bMac<U64> {
        let parts = [&self.version[..], &self.salt, &self.nonce, b"", encrypted];
        let key = self.derive_key(key, FOR_AUTHENTICATION);
        let mut hash: Blake2bMac<U64> = keyed_hash(&key);
        hash.update(&length(&parts));
        for part in parts {
            hash.update(&length(part));
            hash.update(part);
        }
        hash
    }

    /// The key for one `purpose`: HKDF with the keyed `BLAKE2b` in the place
    /// of HMAC. The salt is a part of its information.
    fn derive_key(&self, key: &EncryptionKey, purpose: &[u8]) -> Zeroizing<[u8; 32]> {
        let mut extract: Blake2bMac<U32> = keyed_hash(&[0; 32]);
        extract.update(key.as_bytes());
        let extracted = Zeroizing::new(extract.finalize().into_bytes().into());
        let mut expand: Blake2bMac<U32> = keyed_hash(&extracted);
        expand.update(purpose);
        expand.update(&self.salt);
        expand.update(&[1]);
        Zeroizing::new(expand.finalize().into_bytes().into())
    }
}

/// The `BLAKE2b` hash with a key of 32 bytes.
fn keyed_hash<M: KeyInit>(key: &[u8; 32]) -> M {
    M::new_from_slice(key).unwrap_or_else(|_| unreachable!("BLAKE2b takes a key of 32 bytes"))
}

/// The number of elements as 8 bytes, the lowest first.
fn length<T>(elements: &[T]) -> [u8; 8] {
    (elements.len() as u64).to_le_bytes()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The same random parts give the message of PHP.
    #[test]
    fn writes_the_message_of_php() {
        let recorded: serde_json::Value =
            serde_json::from_str(include_str!("../tests/data/halite_5_2_0.json")).unwrap();
        let key = EncryptionKey::from_text(recorded["key"].as_str().unwrap().as_bytes()).unwrap();
        let message = recorded["messages"][4]["message"].as_str().unwrap();
        let expected = BASE64.decode(message).unwrap();
        let parts = Parts {
            version: VERSION,
            salt: *expected[4..].first_chunk().unwrap(),
            nonce: *expected[36..].first_chunk().unwrap(),
        };
        let mut text = "long ".repeat(60).into_bytes();
        let hash = parts.encrypt(&mut text, &key);
        assert_eq!([text, hash.to_vec()].concat(), expected[60..]);
    }
}
