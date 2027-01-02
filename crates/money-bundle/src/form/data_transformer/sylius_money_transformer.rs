//! `SyliusMoneyTransformer`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/MoneyBundle/Form/DataTransformer/SyliusMoneyTransformer.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\MoneyBundle\Form\DataTransformer\SyliusMoneyTransformer";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS).extends(r"Symfony\Component\Form\Extension\Core\DataTransformer\MoneyToLocalizedStringTransformer")
.method("reverseTransform($value): ?int", reverse_transform)
.register();
}

/// `reverseTransform()`.
fn reverse_transform(this: &Value, args: &[Value]) -> Outcome {
    let mut value = args[0].clone();
    value = this.call_of(
        r"Symfony\Component\Form\Extension\Core\DataTransformer\MoneyToLocalizedStringTransformer",
        "reverseTransform",
        &[&value],
    )?;
    Ok(if value.is_null() {
        Value::Null
    } else {
        php::intval(&php::round(&[&value])?)
    })
}
