//! `PercentFloatToLocalizedStringTransformer`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/PromotionBundle/Form/DataTransformer/PercentFloatToLocalizedStringTransformer.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str =
    r"Sylius\Bundle\PromotionBundle\Form\DataTransformer\PercentFloatToLocalizedStringTransformer";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS).extends(r"Symfony\Component\Form\Extension\Core\DataTransformer\PercentToLocalizedStringTransformer")
.method("reverseTransform(mixed $value): ?float", reverse_transform)
.method("transform(mixed $value): string", transform)
.register();
}

/// `reverseTransform()`.
fn reverse_transform(this: &Value, args: &[Value]) -> Outcome {
    let value = &args[0];
    if !php::is_numeric(&[value])?.is_truthy() {
        return Ok(Value::Null);
    }
    Ok(php::floatval(&this.call_of(r"Symfony\Component\Form\Extension\Core\DataTransformer\PercentToLocalizedStringTransformer", "reverseTransform", &[value])?))
}

/// `transform()`.
fn transform(this: &Value, args: &[Value]) -> Outcome {
    let value = &args[0];
    if !php::is_numeric(&[value])?.is_truthy() {
        return Ok("".into());
    }
    this.call_of(r"Symfony\Component\Form\Extension\Core\DataTransformer\PercentToLocalizedStringTransformer", "transform", &[&php::floatval(value)])
}
