//! `GatewayConfigEncrypter`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Payment/Encryption/GatewayConfigEncrypter.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Payment\Encryption\GatewayConfigEncrypter";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Component\Payment\Encryption\EntityEncrypterInterface"])
        .uses(crate::encryption::encryption_check::encryption_check)
        .property("private EncrypterInterface $encrypter")
        .property("private array|bool $allowedClasses")
        .property("private bool $strictMode")
        .method(
            "__construct(\
                 EncrypterInterface $encrypter, array|bool $allowedClasses = true, bool \
                 $strictMode = false)",
            constructor,
        )
        .method("encrypt(EncryptionAwareInterface $resource): void", encrypt)
        .method("decrypt(EncryptionAwareInterface $resource): void", decrypt)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("encrypter", args[0].clone())?;
    this.set("allowedClasses", args[1].clone())?;
    this.set("strictMode", args[2].clone())?;
    let allowed_classes = &args[1];
    if php::is_array(&[&this.get("allowedClasses")?])?.is_truthy() {
        assert::all_string_not_empty(&[
            allowed_classes,
            &Value::from("Each allowed class must be a non-empty string. Got: %s"),
        ])?;
        assert::all_class_exists(&[
            allowed_classes,
            &Value::from("Allowed class %s does not exist."),
        ])?;
    }
    Ok(Value::Null)
}

/// `encrypt()`.
fn encrypt(this: &Value, args: &[Value]) -> Outcome {
    let resource = &args[0];
    let mut encrypted_config = Value::from(PhpArray::new());
    for (key, value) in resource.call("getConfig", &[])?.pairs()? {
        php::assign(
            &mut encrypted_config,
            &[Some(key.clone())],
            this.get("encrypter")?
                .call("encrypt", &[&php::serialize(&[&value])?])?,
        )?;
    }
    resource.call("setConfig", &[&encrypted_config])?;
    Ok(Value::Null)
}

/// `decrypt()`.
fn decrypt(this: &Value, args: &[Value]) -> Outcome {
    let resource = &args[0];
    let config = resource.call("getConfig", &[])?;
    if same(&Value::from(PhpArray::new()), &config) {
        return Ok(Value::Null);
    }
    if this.get("strictMode")?.is_truthy() {
        this.call("assertFullyEncrypted", &[&config])?;
    } else if !this
        .call("isEncrypted", &[&php::current(&[&config])?])?
        .is_truthy()
    {
        return Ok(Value::Null);
    }
    let mut decrypted_config = Value::from(PhpArray::new());
    for (key, value) in config.pairs()? {
        php::assign(
            &mut decrypted_config,
            &[Some(key.clone())],
            php::unserialize(&[
                &this.get("encrypter")?.call("decrypt", &[&value])?,
                &Value::from(php_array!["allowed_classes" => this.get("allowedClasses")?]),
            ])?,
        )?;
    }
    resource.call("setConfig", &[&decrypted_config])?;
    Ok(Value::Null)
}
