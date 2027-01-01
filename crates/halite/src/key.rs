//! The key and its file: the hexadecimal digits of 4 bytes for the version,
//! the key and the `BLAKE2b` hash of both.
//!
//! Upstream: none

use std::path::Path;
use std::{fmt, fs, io};

use blake2::{Blake2b512, Digest as _};
use zeroize::Zeroizing;

use crate::Error;

const VERSION: [u8; 4] = [0x31, 0x40, 0x05, 0x01];
const CHECKSUM_LENGTH: usize = 64;
const DIGITS: &[u8; 16] = b"0123456789abcdef";

/// The symmetric key of messages. Its memory is cleared after use, and a
/// debug output does not show it.
#[derive(Clone)]
pub struct EncryptionKey(Zeroizing<[u8; 32]>);

impl EncryptionKey {
    /// A new random key.
    ///
    /// # Errors
    ///
    /// [`Error::Random`] when the system gives no random bytes.
    pub fn generate() -> Result<Self, Error> {
        let mut key = Self(Zeroizing::new([0; 32]));
        getrandom::fill(&mut *key.0).map_err(|_| Error::Random)?;
        Ok(key)
    }

    /// Reads the key file `path`.
    ///
    /// # Errors
    ///
    /// [`Error::KeyFile`] when it cannot be read, and the errors of
    /// [`Self::from_text`].
    pub fn load(path: &str) -> Result<Self, Error> {
        let path_of_key = Path::new(path);
        // PHP reads no text from a folder.
        if path_of_key.is_dir() {
            return Self::from_text(b"");
        }
        let text = fs::read(path_of_key).map_err(|_| Error::KeyFile(path.to_owned()))?;
        Self::from_text(&Zeroizing::new(text))
    }

    /// The key of the text of a key file.
    ///
    /// # Errors
    ///
    /// [`Error::KeyEncoding`], [`Error::KeyChecksum`] or [`Error::KeyLength`]
    /// for a wrong text.
    pub fn from_text(text: &[u8]) -> Result<Self, Error> {
        let bytes = from_hexadecimal(text)?;
        let (content, checksum) = bytes
            .split_last_chunk::<CHECKSUM_LENGTH>()
            .filter(|(content, _)| content.len() >= VERSION.len())
            .ok_or(Error::KeyChecksum)?;
        if Blake2b512::digest(content).as_slice() != checksum {
            return Err(Error::KeyChecksum);
        }
        let key = content[VERSION.len()..].try_into();
        key.map(|key| Self(Zeroizing::new(key)))
            .map_err(|_| Error::KeyLength)
    }

    /// The text of the key file.
    pub fn to_text(&self) -> Zeroizing<String> {
        let bytes = Zeroizing::new([VERSION.as_slice(), &*self.0].concat());
        let checksum = Blake2b512::digest(&*bytes);
        let mut text = Zeroizing::new(String::with_capacity(2 * (bytes.len() + CHECKSUM_LENGTH)));
        for byte in bytes.iter().chain(checksum.iter()) {
            for digit in [byte >> 4, byte & 15] {
                text.push(DIGITS[usize::from(digit)].into());
            }
        }
        text
    }

    /// Writes the key file `path`.
    ///
    /// # Errors
    ///
    /// When the file cannot be written.
    pub fn save(&self, path: &Path) -> io::Result<()> {
        fs::write(path, self.to_text().as_bytes())
    }

    /// The bytes of the key.
    pub fn as_bytes(&self) -> &[u8; 32] {
        &self.0
    }
}

impl fmt::Debug for EncryptionKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("EncryptionKey").finish_non_exhaustive()
    }
}

/// The bytes of hexadecimal digits. A last digit alone is no byte, so the
/// checksum of such a file is wrong, as in PHP.
fn from_hexadecimal(text: &[u8]) -> Result<Zeroizing<Vec<u8>>, Error> {
    let mut bytes = Zeroizing::new(Vec::with_capacity(text.len() / 2));
    let mut high = None;
    for &character in text {
        let digit = char::from(character)
            .to_digit(16)
            .and_then(|digit| u8::try_from(digit).ok())
            .ok_or(Error::KeyEncoding)?;
        match high.take() {
            Some(high) => bytes.push(high << 4 | digit),
            None => high = Some(digit),
        }
    }
    Ok(bytes)
}
