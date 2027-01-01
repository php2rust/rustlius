//! `FormatMoneyExtension`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/MoneyBundle/Twig/FormatMoneyExtension.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\MoneyBundle\Twig\FormatMoneyExtension";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Twig\Extension\AbstractExtension")
        .import(&[r"Sylius\Bundle\MoneyBundle\Formatter\MoneyFormatterInterface"])
        .property("private MoneyFormatterInterface $moneyFormatter")
        .method(
            "__construct(MoneyFormatterInterface $moneyFormatter)",
            constructor,
        )
        .method("getFilters(): array", get_filters)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("moneyFormatter", args[0].clone())?;
    Ok(Value::Null)
}

/// `getFilters()`.
fn get_filters(this: &Value, _: &[Value]) -> Outcome {
    Ok(Value::from(php_array![construct(
        r"Twig\TwigFilter",
        &[
            &Value::from("sylius_format_money"),
            &Value::from(php_array![this.get("moneyFormatter")?, "format"])
        ]
    )?]))
}
