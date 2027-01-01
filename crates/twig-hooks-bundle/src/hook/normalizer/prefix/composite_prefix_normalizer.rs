//! `CompositePrefixNormalizer`.
//!
//! Upstream: sylius/twig-hooks/src/Hook/Normalizer/Prefix/CompositePrefixNormalizer.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\TwigHooks\Hook\Normalizer\Prefix\CompositePrefixNormalizer";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\TwigHooks\Hook\Normalizer\Prefix\PrefixNormalizerInterface"])
        .property("private readonly array $prefixNormalizers")
        .method("__construct(iterable $prefixNormalizers)", constructor)
        .method("normalize(string $prefix): string", normalize)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    let prefix_normalizers = &args[0];
    this.set(
        "prefixNormalizers",
        if prefix_normalizers.is_a("Traversable") {
            php::iterator_to_array(&[prefix_normalizers])?
        } else {
            prefix_normalizers.clone()
        },
    )?;
    Ok(Value::Null)
}

/// `normalize()`.
fn normalize(this: &Value, args: &[Value]) -> Outcome {
    let prefix = &args[0];
    let mut normalized_prefix = prefix.clone();
    for (_, prefix_normalizer) in this.get("prefixNormalizers")?.pairs()? {
        normalized_prefix = prefix_normalizer.call("normalize", &[&normalized_prefix])?;
    }
    Ok(normalized_prefix)
}
