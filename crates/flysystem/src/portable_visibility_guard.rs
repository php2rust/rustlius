//! `PortableVisibilityGuard`.
//!
//! Upstream: league/flysystem/src/PortableVisibilityGuard.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"League\Flysystem\PortableVisibilityGuard";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .method(
            "static guardAgainstInvalidInput(string $visibility): void",
            guard_against_invalid_input,
        )
        .register();
}

/// `guardAgainstInvalidInput()`.
fn guard_against_invalid_input(_: &Value, args: &[Value]) -> Outcome {
    let visibility = &args[0];
    if !same(visibility, &Value::from("public")) && !same(visibility, &Value::from("private")) {
        let class_name = r"League\Flysystem\Visibility".into();
        return Err(php::to_thrown(&call_static(
            r"League\Flysystem\InvalidVisibilityProvided",
            "withVisibility",
            &[
                visibility,
                &php::concat(&[
                    &Value::from("either "),
                    &class_name,
                    &Value::from("::PUBLIC or "),
                    &class_name,
                    &Value::from("::PRIVATE"),
                ])?,
            ],
        )?));
    }
    Ok(Value::Null)
}
