//! `RemoveSectionPartNormalizer`.
//!
//! Upstream: sylius/twig-hooks/src/Hook/Normalizer/Prefix/RemoveSectionPartNormalizer.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\TwigHooks\Hook\Normalizer\Prefix\RemoveSectionPartNormalizer";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\TwigHooks\Hook\Normalizer\Prefix\PrefixNormalizerInterface"])
        .property("private readonly string|false $separator")
        .method("__construct(string|false $separator)", constructor)
        .method("normalize(string $prefix): string", normalize)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("separator", args[0].clone())?;
    Ok(Value::Null)
}

/// `normalize()`.
fn normalize(this: &Value, args: &[Value]) -> Outcome {
    let prefix = &args[0];
    if same(&Value::from(false), &this.get("separator")?) {
        return Ok(prefix.clone());
    }
    let parts = php::explode(&[&Value::from("."), prefix])?;
    let mut result = Value::from(PhpArray::new());
    for (_, part) in parts.pairs()? {
        let hook_name_exploded_by_section_separator =
            php::explode(&[&this.get("separator")?, &part])?;
        php::assign(
            &mut result,
            &[None],
            php::current(&[&hook_name_exploded_by_section_separator])?,
        )?;
    }
    php::implode(&[&Value::from("."), &result])
}
