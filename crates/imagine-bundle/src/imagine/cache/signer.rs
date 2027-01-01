//! `Signer`.
//!
//! Upstream: liip/imagine-bundle/Imagine/Cache/Signer.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Liip\ImagineBundle\Imagine\Cache\Signer";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Liip\ImagineBundle\Imagine\Cache\SignerInterface"])
        .property("private $secret")
        .setter("__construct($secret)", "secret")
        .method("sign($path, ?array $runtimeConfig = null)", sign)
        .method("check($hash, $path, ?array $runtimeConfig = null)", check)
        .register();
}

/// `sign()`.
fn sign(this: &Value, args: &[Value]) -> Outcome {
    let path = &args[0];
    let mut runtime_config = args[1].clone();
    if runtime_config.is_truthy() {
        runtime_config = texts(&runtime_config)?;
    }
    php::mb_substr(&[
        &php::preg_replace(&[
            &Value::from("/[^a-zA-Z0-9-_]/"),
            &Value::from(""),
            &php::base64_encode(&[&php::hash_hmac(&[
                &Value::from("sha256"),
                &php::concat(&[
                    &php::ltrim(&[path, &Value::from("/")])?,
                    &match Value::from(runtime_config.is_null()) {
                        value if value.is_truthy() => value,
                        _ => php::serialize(&[&runtime_config])?,
                    },
                ])?,
                &this.get("secret")?,
                &Value::from(true),
            ])?])?,
        ])?,
        &Value::from(0),
        &Value::from(8),
    ])
}

/// The array with each value as text, as `array_walk_recursive()` makes it.
fn texts(values: &Value) -> Outcome {
    let mut all = PhpArray::new();
    for (key, value) in values.pairs()? {
        let value = if value.as_array().is_some() {
            texts(&value)?
        } else {
            php::concat(&[&value])?
        };
        all.insert(php::key(&key)?, value);
    }
    Ok(Value::from(all))
}

/// `check()`.
fn check(this: &Value, args: &[Value]) -> Outcome {
    let hash = &args[0];
    let path = &args[1];
    let runtime_config = &args[2];
    Ok(Value::from(
        php::is_string(&[hash])?.is_truthy()
            && php::hash_equals(&[&this.call("sign", &[path, runtime_config])?, hash])?.is_truthy(),
    ))
}
