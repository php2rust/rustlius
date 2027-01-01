//! `HookableMetadataFactory`.
//!
//! Upstream: sylius/twig-hooks/src/Hookable/Metadata/HookableMetadataFactory.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\TwigHooks\Hookable\Metadata\HookableMetadataFactory";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\TwigHooks\Hookable\Metadata\HookableMetadataFactoryInterface"])
        .import(&[
            r"Sylius\TwigHooks\Bag\DataBagInterface",
            r"Sylius\TwigHooks\Bag\ScalarDataBagInterface",
            r"Sylius\TwigHooks\Hook\Metadata\HookMetadata",
            r"Sylius\TwigHooks\Hook\Normalizer\Prefix\PrefixNormalizerInterface",
        ])
        .property("private readonly PrefixNormalizerInterface $prefixNormalizer")
        .method(
            "__construct(PrefixNormalizerInterface $prefixNormalizer)",
            constructor,
        )
        .method(
            "create(\
                 HookMetadata $hookMetadata, DataBagInterface $context, ScalarDataBagInterface \
                 $configuration, array $prefixes = []): HookableMetadata",
            create,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("prefixNormalizer", args[0].clone())?;
    Ok(Value::Null)
}

/// `create()`.
fn create(this: &Value, args: &[Value]) -> Outcome {
    let hook_metadata = &args[0];
    let context = &args[1];
    let configuration = &args[2];
    let mut prefixes = args[3].clone();
    prefixes = php::array_map(&[
        &Value::from(php_array![this.get("prefixNormalizer")?, "normalize"]),
        &prefixes,
    ])?;
    construct(
        r"Sylius\TwigHooks\Hookable\Metadata\HookableMetadata",
        &[hook_metadata, context, configuration, &prefixes],
    )
}
