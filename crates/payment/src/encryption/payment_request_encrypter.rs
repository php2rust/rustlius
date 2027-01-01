//! `PaymentRequestEncrypter`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Payment/Encryption/PaymentRequestEncrypter.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Payment\Encryption\PaymentRequestEncrypter";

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
    if !resource.call("getPayload", &[])?.is_null() {
        resource.call(
            "setPayload",
            &[&this.get("encrypter")?.call(
                "encrypt",
                &[&php::serialize(&[&resource.call("getPayload", &[])?])?],
            )?],
        )?;
    }
    let mut encrypted_request_data = Value::from(PhpArray::new());
    for (key, value) in resource.call("getResponseData", &[])?.pairs()? {
        php::assign(
            &mut encrypted_request_data,
            &[Some(key.clone())],
            this.get("encrypter")?
                .call("encrypt", &[&php::serialize(&[&value])?])?,
        )?;
    }
    resource.call("setResponseData", &[&encrypted_request_data])?;
    Ok(Value::Null)
}

/// `decrypt()`.
fn decrypt(this: &Value, args: &[Value]) -> Outcome {
    let resource = &args[0];
    let payload = resource.call("getPayload", &[])?;
    if !payload.is_null() {
        if this.get("strictMode")?.is_truthy()
            && !this.call("isEncrypted", &[&payload])?.is_truthy()
        {
            return Err(php::to_thrown(&call_static(
                r"Sylius\Component\Payment\Encryption\Exception\EncryptionException",
                "dataIsNotFullyEncrypted",
                &[],
            )?));
        }
        if this.call("isEncrypted", &[&payload])?.is_truthy() {
            resource.call(
                "setPayload",
                &[&php::unserialize(&[
                    &this.get("encrypter")?.call("decrypt", &[&payload])?,
                    &Value::from(php_array!["allowed_classes" => this.get("allowedClasses")?]),
                ])?],
            )?;
        }
    }
    let response_data = resource.call("getResponseData", &[])?;
    if same(&Value::from(PhpArray::new()), &response_data) {
        return Ok(Value::Null);
    }
    if this.get("strictMode")?.is_truthy() {
        this.call("assertFullyEncrypted", &[&response_data])?;
    } else if !this
        .call("isEncrypted", &[&php::current(&[&response_data])?])?
        .is_truthy()
    {
        return Ok(Value::Null);
    }
    let mut decrypted_request_data = Value::from(PhpArray::new());
    for (key, value) in response_data.pairs()? {
        php::assign(
            &mut decrypted_request_data,
            &[Some(key.clone())],
            php::unserialize(&[
                &this.get("encrypter")?.call("decrypt", &[&value])?,
                &Value::from(php_array!["allowed_classes" => this.get("allowedClasses")?]),
            ])?,
        )?;
    }
    resource.call("setResponseData", &[&decrypted_request_data])?;
    Ok(Value::Null)
}
