//! `Canonicalizer`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/User/Canonicalizer/Canonicalizer.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\User\Canonicalizer\Canonicalizer";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Component\User\Canonicalizer\CanonicalizerInterface"])
        .method("canonicalize(?string $string): ?string", canonicalize)
        .register();
}

/// `canonicalize()`.
fn canonicalize(_: &Value, args: &[Value]) -> Outcome {
    let string = &args[0];
    Ok(if string.is_null() {
        Value::Null
    } else {
        php::mb_convert_case(&[
            string,
            &Value::from(1),
            &match php::mb_detect_encoding(&[string])? {
                value if value.is_truthy() => value,
                _ => Value::Null,
            },
        ])?
    })
}
