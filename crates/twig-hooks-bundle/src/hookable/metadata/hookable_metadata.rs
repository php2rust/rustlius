//! `HookableMetadata`.
//!
//! Upstream: sylius/twig-hooks/src/Hookable/Metadata/HookableMetadata.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\TwigHooks\Hookable\Metadata\HookableMetadata";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .import(&[
            r"Sylius\TwigHooks\Bag\DataBagInterface",
            r"Sylius\TwigHooks\Bag\ScalarDataBagInterface",
            r"Sylius\TwigHooks\Hook\Metadata\HookMetadata",
        ])
        .property("readonly HookMetadata $renderedBy")
        .property("readonly DataBagInterface $context")
        .property("readonly ScalarDataBagInterface $configuration")
        .property("readonly array $prefixes")
        .method(
            "__construct(\
                 HookMetadata $renderedBy, DataBagInterface $context, ScalarDataBagInterface \
                 $configuration, array $prefixes = [])",
            constructor,
        )
        .method("hasPrefixes(): bool", has_prefixes)
        .method(
            "withConfiguration(ScalarDataBagInterface $configuration): self",
            with_configuration,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("renderedBy", args[0].clone())?;
    this.set("context", args[1].clone())?;
    this.set("configuration", args[2].clone())?;
    this.set("prefixes", args[3].clone())?;
    let prefixes = &args[3];
    for (_, prefix) in prefixes.pairs()? {
        if !php::is_string(&[&prefix])?.is_truthy() {
            return Err(php::exception(
                "InvalidArgumentException",
                &[&Value::from("Parent name must be a string.")],
            )?);
        }
    }
    Ok(Value::Null)
}

/// `hasPrefixes()`.
fn has_prefixes(this: &Value, _: &[Value]) -> Outcome {
    Ok(Value::from(ops::less(
        &Value::from(0),
        &php::count(&[&this.get("prefixes")?])?,
    )))
}

/// `withConfiguration()`.
fn with_configuration(this: &Value, args: &[Value]) -> Outcome {
    let configuration = &args[0];
    construct(
        r"Sylius\TwigHooks\Hookable\Metadata\HookableMetadata",
        &[
            &this.get("renderedBy")?,
            &this.get("context")?,
            configuration,
            &this.get("prefixes")?,
        ],
    )
}
