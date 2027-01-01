//! `HookMetadata`.
//!
//! Upstream: sylius/twig-hooks/src/Hook/Metadata/HookMetadata.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\TwigHooks\Hook\Metadata\HookMetadata";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .import(&[r"Sylius\TwigHooks\Bag\DataBagInterface"])
        .property("readonly string $name")
        .property("readonly DataBagInterface $context")
        .method(
            "__construct(string $name, DataBagInterface $context)",
            constructor,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("name", args[0].clone())?;
    this.set("context", args[1].clone())?;
    Ok(Value::Null)
}
