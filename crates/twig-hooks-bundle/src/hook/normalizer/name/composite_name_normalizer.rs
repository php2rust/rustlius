//! `CompositeNameNormalizer`.
//!
//! Upstream: sylius/twig-hooks/src/Hook/Normalizer/Name/CompositeNameNormalizer.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\TwigHooks\Hook\Normalizer\Name\CompositeNameNormalizer";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\TwigHooks\Hook\Normalizer\Name\NameNormalizerInterface"])
        .property("private readonly array $nameNormalizers")
        .method("__construct(iterable $nameNormalizers)", constructor)
        .method("normalize(string $name): string", normalize)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    let name_normalizers = &args[0];
    this.set(
        "nameNormalizers",
        if name_normalizers.is_a("Traversable") {
            php::iterator_to_array(&[name_normalizers])?
        } else {
            name_normalizers.clone()
        },
    )?;
    Ok(Value::Null)
}

/// `normalize()`.
fn normalize(this: &Value, args: &[Value]) -> Outcome {
    let name = &args[0];
    let mut normalized_hook_name = name.clone();
    for (_, name_normalizer) in this.get("nameNormalizers")?.pairs()? {
        normalized_hook_name = name_normalizer.call("normalize", &[&normalized_hook_name])?;
    }
    Ok(normalized_hook_name)
}
