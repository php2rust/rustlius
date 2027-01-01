//! Messages and key files in the format of Halite 5: authenticated
//! encryption with a symmetric key.
//!
//! This is not a port of the source of paragonie/halite, whose licence is
//! the MPL-2.0. It is written from the documents of its format and from the
//! results of the program (`oracle/record_halite.php`).
//!
//! A message is the text in the URL-safe Base64 of these parts:
//!
//! | Bytes | Part |
//! | --- | --- |
//! | 4 | `31 42 05 00` or `31 42 05 01` |
//! | 32 | a random salt for the keys |
//! | 24 | a random nonce |
//! | any | the text, encrypted with `XChaCha20` |
//! | 64 | the keyed `BLAKE2b` hash of the other parts |
//!
//! The messages of version 4 and earlier, which have other ciphers, and the
//! encryption with a key pair are not here.
//!
//! Upstream: none

mod crypto;
mod error;
mod key;

pub use crypto::{decrypt, encrypt};
pub use error::Error;
pub use key::EncryptionKey;
