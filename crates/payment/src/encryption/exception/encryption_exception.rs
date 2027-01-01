//! `EncryptionException`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Payment/Encryption/Exception/EncryptionException.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Payment\Encryption\Exception\EncryptionException";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends("RuntimeException")
        .import(&["Throwable"])
        .method(
            "static cannotEncrypt(Throwable $previousException): self",
            cannot_encrypt,
        )
        .method(
            "static cannotDecrypt(Throwable $previousException): self",
            cannot_decrypt,
        )
        .method(
            "static invalidKey(Throwable $previousException): self",
            invalid_key,
        )
        .method(
            "static dataIsNotFullyEncrypted(?Throwable $previousException = null): self",
            data_is_not_fully_encrypted,
        )
        .register();
}

/// `cannotEncrypt()`.
fn cannot_encrypt(_: &Value, args: &[Value]) -> Outcome {
    let previous_exception = &args[0];
    construct(
        r"Sylius\Component\Payment\Encryption\Exception\EncryptionException",
        &[
            &Value::from("Cannot encrypt data."),
            &Value::from(0),
            previous_exception,
        ],
    )
}

/// `cannotDecrypt()`.
fn cannot_decrypt(_: &Value, args: &[Value]) -> Outcome {
    let previous_exception = &args[0];
    construct(
        r"Sylius\Component\Payment\Encryption\Exception\EncryptionException",
        &[
            &Value::from("Cannot decrypt data."),
            &Value::from(0),
            previous_exception,
        ],
    )
}

/// `invalidKey()`.
fn invalid_key(_: &Value, args: &[Value]) -> Outcome {
    let previous_exception = &args[0];
    construct(
        r"Sylius\Component\Payment\Encryption\Exception\EncryptionException",
        &[
            &Value::from("Invalid encryption key."),
            &Value::from(0),
            previous_exception,
        ],
    )
}

/// `dataIsNotFullyEncrypted()`.
fn data_is_not_fully_encrypted(_: &Value, args: &[Value]) -> Outcome {
    let previous_exception = &args[0];
    construct(
        r"Sylius\Component\Payment\Encryption\Exception\EncryptionException",
        &[
            &Value::from(
                "Cannot decrypt data that is not fully encrypted while strict mode is \
                 enabled.",
            ),
            &Value::from(0),
            previous_exception,
        ],
    )
}
