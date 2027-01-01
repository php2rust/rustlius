//! `SlugGenerator`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Product/Generator/SlugGenerator.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Product\Generator\SlugGenerator";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Component\Product\Generator\SlugGeneratorInterface"])
        .import(&[r"Symfony\Component\String\Slugger\SluggerInterface"])
        .property("private ?SluggerInterface $slugger")
        .method(
            "__construct(?SluggerInterface $slugger = null)",
            constructor,
        )
        .method("generate(string $name): string", generate)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("slugger", args[0].clone())?;
    if this.get("slugger")?.is_null() {
        php::trigger_deprecation(&[
            &Value::from("sylius/product"),
            &Value::from("2.3"),
            &Value::from(
                "Not passing a \"%s\" to \"%s\" is deprecated and will be required in Sylius \
                 3.0.",
            ),
            &Value::from(r"Symfony\Component\String\Slugger\SluggerInterface"),
            &Value::from(r"Sylius\Component\Product\Generator\SlugGenerator"),
        ])?;
    }
    Ok(Value::Null)
}

/// `generate()`.
fn generate(this: &Value, args: &[Value]) -> Outcome {
    let mut name = args[0].clone();
    if !this.get("slugger")?.is_null() {
        return this
            .get("slugger")?
            .call("slug", &[&name])?
            .call("lower", &[])?
            .call("toString", &[]);
    }
    name = php::str_replace(&[&Value::from("'"), &Value::from("-"), &name])?;
    call_static(
        r"Behat\Transliterator\Transliterator",
        "transliterate",
        &[&name],
    )
}
