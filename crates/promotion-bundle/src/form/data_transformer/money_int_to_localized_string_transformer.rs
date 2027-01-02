//! `MoneyIntToLocalizedStringTransformer`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/PromotionBundle/Form/DataTransformer/MoneyIntToLocalizedStringTransformer.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str =
    r"Sylius\Bundle\PromotionBundle\Form\DataTransformer\MoneyIntToLocalizedStringTransformer";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS).extends(r"Symfony\Component\Form\Extension\Core\DataTransformer\MoneyToLocalizedStringTransformer")
.method("reverseTransform(mixed $value): ?int", reverse_transform)
.method("transform(mixed $value): string", transform)
.register();
}

/// `reverseTransform()`.
fn reverse_transform(this: &Value, args: &[Value]) -> Outcome {
    let value = &args[0];
    if !php::is_numeric(&[value])?.is_truthy() {
        return Ok(Value::Null);
    }
    Ok(php::intval(&this.call_of(
        r"Symfony\Component\Form\Extension\Core\DataTransformer\MoneyToLocalizedStringTransformer",
        "reverseTransform",
        &[value],
    )?))
}

/// `transform()`.
fn transform(this: &Value, args: &[Value]) -> Outcome {
    let value = &args[0];
    if !php::is_numeric(&[value])?.is_truthy() {
        return Ok("".into());
    }
    this.call_of(
        r"Symfony\Component\Form\Extension\Core\DataTransformer\MoneyToLocalizedStringTransformer",
        "transform",
        &[value],
    )
}
