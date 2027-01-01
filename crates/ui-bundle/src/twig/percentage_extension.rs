//! `PercentageExtension`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/UiBundle/Twig/PercentageExtension.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\UiBundle\Twig\PercentageExtension";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Twig\Extension\AbstractExtension")
        .method("getFilters(): array", get_filters)
        .method("getPercentage(float $number): string", get_percentage)
        .register();
}

/// `getFilters()`.
fn get_filters(this: &Value, _: &[Value]) -> Outcome {
    Ok(Value::from(php_array![construct(
        r"Twig\TwigFilter",
        &[
            &Value::from("sylius_percentage"),
            &Value::from(php_array![this.clone(), "getPercentage"])
        ]
    )?]))
}

/// `getPercentage()`.
fn get_percentage(_: &Value, args: &[Value]) -> Outcome {
    let number = &args[0];
    let percentage = ops::mul(number, &Value::from(100))?;
    php::concat(&[&percentage, &Value::from(" %")])
}
