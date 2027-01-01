//! `EncryptionCheckTrait`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Payment/Encryption/EncryptionCheckTrait.php

use php_class::prelude::*;

/// Adds the members of the trait.
pub fn encryption_check(class: Class) -> Class {
    class
        .method("protected isEncrypted(mixed $value): bool", is_encrypted)
        .method(
            "protected assertFullyEncrypted(array $values): void",
            assert_fully_encrypted,
        )
}

/// `isEncrypted()`.
fn is_encrypted(_: &Value, args: &[Value]) -> Outcome {
    let value = &args[0];
    Ok(Value::from(
        php::is_string(&[value])?.is_truthy()
            && php::str_ends_with(&[value, &Value::from("#ENCRYPTED")])?.is_truthy(),
    ))
}

/// `assertFullyEncrypted()`.
fn assert_fully_encrypted(this: &Value, args: &[Value]) -> Outcome {
    let values = &args[0];
    for (_, value) in values.pairs()? {
        if !this.call("isEncrypted", &[&value])?.is_truthy() {
            return Err(php::to_thrown(&call_static(
                r"Sylius\Component\Payment\Encryption\Exception\EncryptionException",
                "dataIsNotFullyEncrypted",
                &[],
            )?));
        }
    }
    Ok(Value::Null)
}
