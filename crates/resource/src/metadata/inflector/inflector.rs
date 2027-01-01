//! `Inflector`.
//!
//! Upstream: sylius/resource-bundle/src/Component/src/Metadata/Inflector/Inflector.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Resource\Metadata\Inflector\Inflector";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Resource\Metadata\Inflector\InflectorInterface"])
        .method("tableize(string $string): string", tableize)
        .method("pluralize(string $string): string", pluralize)
        .method("dashize(string $string): string", dashize)
        .register();
}

/// `tableize()`.
fn tableize(_: &Value, args: &[Value]) -> Outcome {
    let string = &args[0];
    construct(r"Symfony\Component\String\UnicodeString", &[string])?
        .call("snake", &[])?
        .call("toString", &[])
}

/// `pluralize()`.
fn pluralize(_: &Value, args: &[Value]) -> Outcome {
    let string = &args[0];
    let mut pluralize = construct(r"Symfony\Component\String\Inflector\EnglishInflector", &[])?
        .call("pluralize", &[string])?;
    Ok(if pluralize.is_truthy() {
        php::array_pop(&mut pluralize, &[])?
    } else {
        "".into()
    })
}

/// `dashize()`.
fn dashize(this: &Value, args: &[Value]) -> Outcome {
    let string = &args[0];
    php::strtr(&[
        &this.call("tableize", &[string])?,
        &Value::from(php_array!["_" => "-"]),
    ])
}
