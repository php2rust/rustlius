//! `Encrypter`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Payment/Encryption/Encrypter.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Payment\Encryption\Encrypter";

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
    let data = &args[0];
    match php::attempt(|| {
        php::concat(&[
            &call_static(
                r"ParagonIE\Halite\Symmetric\Crypto",
                "encrypt",
                &[
                    &construct(r"ParagonIE\HiddenString\HiddenString", &[data])?,
                    &this.call("getKey", &[])?,
                ],
            )?,
            &Value::from("#ENCRYPTED"),
        ])
    }) {
        Ok(value) => return Ok(value),
        Err(thrown)
            if php::is_thrown(
                &thrown,
                &[
                    r"ParagonIE\Halite\Alerts\HaliteAlert",
                    "SodiumException",
                    "TypeError",
                ],
            ) =>
        {
            let exception = php::caught(thrown);
            return Err(php::to_thrown(&call_static(
                r"Sylius\Component\Payment\Encryption\Exception\EncryptionException",
                "cannotEncrypt",
                &[&exception],
            )?));
        }
        Err(thrown) => return Err(thrown),
    }
}

/// `decrypt()`.
fn decrypt(this: &Value, args: &[Value]) -> Outcome {
    let mut data = args[0].clone();
    if !php::str_ends_with(&[&data, &Value::from("#ENCRYPTED")])?.is_truthy() {
        if this.get("strictDecryption")?.is_truthy() {
            return Err(php::to_thrown(&call_static(
                r"Sylius\Component\Payment\Encryption\Exception\EncryptionException",
                "cannotDecrypt",
                &[&construct(
                    "RuntimeException",
                    &[&Value::from("Data is not encrypted.")],
                )?],
            )?));
        }
        return Ok(data);
    }
    match php::attempt(|| {
        data = php::substr(&[&data, &Value::from(0), &Value::from(-10)])?;
        call_static(
            r"ParagonIE\Halite\Symmetric\Crypto",
            "decrypt",
            &[&data, &this.call("getKey", &[])?],
        )?
        .call("getString", &[])
    }) {
        Ok(value) => return Ok(value),
        Err(thrown)
            if php::is_thrown(
                &thrown,
                &[
                    r"ParagonIE\Halite\Alerts\HaliteAlert",
                    "SodiumException",
                    "TypeError",
                ],
            ) =>
        {
            let exception = php::caught(thrown);
            return Err(php::to_thrown(&call_static(
                r"Sylius\Component\Payment\Encryption\Exception\EncryptionException",
                "cannotDecrypt",
                &[&exception],
            )?));
        }
        Err(thrown) => return Err(thrown),
    }
}

/// `getKey()`.
fn get_key(this: &Value, _: &[Value]) -> Outcome {
    if this.get("key")?.is_null() {
        match php::attempt(|| {
            this.set(
                "key",
                call_static(
                    r"ParagonIE\Halite\KeyFactory",
                    "loadEncryptionKey",
                    &[&this.get("encryptionKeyPath")?],
                )?,
            )?;
            Ok(())
        }) {
            Ok(()) => {}
            Err(thrown)
                if php::is_thrown(
                    &thrown,
                    &[
                        r"ParagonIE\Halite\Alerts\CannotPerformOperation",
                        r"ParagonIE\Halite\Alerts\InvalidKey",
                    ],
                ) =>
            {
                let exception = php::caught(thrown);
                return Err(php::to_thrown(&call_static(
                    r"Sylius\Component\Payment\Encryption\Exception\EncryptionException",
                    "invalidKey",
                    &[&exception],
                )?));
            }
            Err(thrown) => return Err(thrown),
        }
    }
    this.get("key")
}
