//! `StringHumanizer`.
//!
//! Upstream: sylius/resource-bundle/src/Component/src/Humanizer/StringHumanizer.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Resource\Humanizer\StringHumanizer";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .method("static humanize(string $subject): string", humanize)
        .register();
}

/// `humanize()`.
fn humanize(_: &Value, args: &[Value]) -> Outcome {
    let subject = &args[0];
    php::strtolower(&[&php::trim(&[&php::strval(&php::preg_replace(&[
        &Value::from(php_array!["/([A-Z])/", r"/[_\s]+/"]),
        &Value::from(php_array!["_$1", " "]),
        subject,
    ])?)?])?])
}
