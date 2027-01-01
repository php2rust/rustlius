//! `Encrypter`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Payment/Encryption/Encrypter.php

use halite::EncryptionKey;
use php_class::prelude::*;
use php2rs_compatibility_tools::value::{PhpObject, Thrown};

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Payment\Encryption\Encrypter";

/// `EncrypterInterface::ENCRYPTION_SUFFIX`.
const SUFFIX: &str = "#ENCRYPTED";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Component\Payment\Encryption\EncrypterInterface"])
        .import(&[r"ParagonIE\Halite\Symmetric\EncryptionKey"])
        .property("private ?EncryptionKey $key = null")
        .property("private readonly string $encryptionKeyPath")
        .property("private readonly bool $strictDecryption")
        .method(
            "__construct(string $encryptionKeyPath, bool $strictDecryption = false)",
            constructor,
        )
        .method("encrypt(string $data): string", encrypt)
        .method("decrypt(string $data): string", decrypt)
        .method("private getKey(): EncryptionKey", get_key)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("encryptionKeyPath", args[0].clone())?;
    this.set("strictDecryption", args[1].clone())?;
    Ok(Value::Null)
}

/// `encrypt()`.
fn encrypt(this: &Value, args: &[Value]) -> Outcome {
    let text = args[0].to_php_string().unwrap_or_default();
    with_key(this, |key| halite::encrypt(text.as_bytes(), key))?
        .map(|message| Value::from(message + SUFFIX))
        .map_err(|error| exception("cannotEncrypt", thrown(&error)))
}

/// `decrypt()`.
fn decrypt(this: &Value, args: &[Value]) -> Outcome {
    let text = args[0].to_php_string().unwrap_or_default();
    let Some(message) = text.as_bytes().strip_suffix(SUFFIX.as_bytes()) else {
        if this.get("strictDecryption")?.is_truthy() {
            let previous = Thrown::new("RuntimeException", "Data is not encrypted.", 0);
            return Err(exception("cannotDecrypt", previous));
        }
        return Ok(args[0].clone());
    };
    with_key(this, |key| halite::decrypt(message, key))?
        .map(|text| Value::String(text.as_slice().into()))
        .map_err(|error| exception("cannotDecrypt", thrown(&error)))
}

/// Gives the key to `run`. The key is read from its file one time.
fn with_key<T>(this: &Value, run: impl FnOnce(&EncryptionKey) -> T) -> Outcome<T> {
    let key = this.call("getKey", &[])?;
    key.as_object()
        .and_then(|key| key.downcast_ref::<Key>())
        .map(|key| run(&key.0))
        .ok_or_else(|| Thrown::new("TypeError", "The encryption key has another class.", 0))
}

/// `getKey()`.
fn get_key(this: &Value, _: &[Value]) -> Outcome {
    if this.get("key")?.is_null() {
        let key =
            EncryptionKey::load(&this.get("encryptionKeyPath")?.text()?).map_err(|error| {
                let thrown = thrown(&error);
                // PHP does not catch this one.
                if error == halite::Error::KeyEncoding {
                    return thrown;
                }
                exception("invalidKey", thrown)
            })?;
        this.set("key", Value::new_object(Key(key)))?;
    }
    this.get("key")
}

/// The object in the property `$key`. It does not show its bytes.
#[derive(Debug)]
struct Key(EncryptionKey);

impl PhpObject for Key {
    fn class(&self) -> &'static str {
        r"ParagonIE\Halite\Symmetric\EncryptionKey"
    }

    fn properties(&self) -> PhpArray {
        PhpArray::new()
    }
}

/// The exception that PHP has for `error`.
fn thrown(error: &halite::Error) -> Thrown {
    Thrown::new(error.class(), error.to_string(), 0)
}

/// `EncryptionException::$constructor($previous)`.
fn exception(constructor: &str, previous: Thrown) -> Thrown {
    let made = call_static(
        super::exception::encryption_exception::CLASS,
        constructor,
        &[&php::caught(previous)],
    );
    made.map_or_else(|thrown| thrown, |made| php::to_thrown(&made))
}
