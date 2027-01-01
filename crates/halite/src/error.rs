//! The errors, with the classes and texts that the PHP program has.
//!
//! Upstream: none

use std::{error, fmt};

/// Why a message or a key file cannot be used.
#[derive(Clone, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub enum Error {
    /// The system gives no random bytes.
    Random,
    /// The message has characters that are not of the URL-safe Base64.
    Encoding,
    /// The message is shorter than its parts without a text.
    TooShort,
    /// The message does not start with the version 5 of the format.
    Version,
    /// The message was changed, or it was made with another key.
    Authentication,
    /// The key file is not there or cannot be read.
    KeyFile(String),
    /// The key file has characters that are not hexadecimal digits.
    KeyEncoding,
    /// The checksum of the key file is wrong.
    KeyChecksum,
    /// The key does not have 32 bytes.
    KeyLength,
}

impl Error {
    /// The class of the exception in PHP.
    pub const fn class(&self) -> &'static str {
        match self {
            Self::Random => r"Random\RandomException",
            Self::Encoding | Self::TooShort | Self::Version | Self::Authentication => {
                r"ParagonIE\Halite\Alerts\InvalidMessage"
            }
            Self::KeyFile(_) => r"ParagonIE\Halite\Alerts\CannotPerformOperation",
            Self::KeyEncoding => "RangeException",
            Self::KeyChecksum | Self::KeyLength => r"ParagonIE\Halite\Alerts\InvalidKey",
        }
    }
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Random => "Could not gather sufficient random data",
            Self::Encoding => "Invalid character encoding",
            Self::TooShort => "Message is too short",
            Self::Version => "Invalid version tag",
            Self::Authentication => "Invalid message authentication code",
            Self::KeyFile(path) => return write!(f, "Cannot read keyfile: {path}"),
            Self::KeyEncoding => "Expected hexadecimal character",
            Self::KeyChecksum => "Checksum validation fail",
            Self::KeyLength => "Encryption key must be CRYPTO_STREAM_KEYBYTES (32) bytes long",
        })
    }
}

impl error::Error for Error {}
