//! `TaxCalculationStrategy`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/Taxation/Strategy/TaxCalculationStrategy.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\CoreBundle\Taxation\Strategy\TaxCalculationStrategy";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Component\Core\Taxation\Strategy\TaxCalculationStrategyInterface"])
        .import(&[
            r"Sylius\Component\Addressing\Model\ZoneInterface",
            r"Sylius\Component\Core\Model\OrderInterface",
        ])
        .property("private iterable $applicators")
        .property("private string $type")
        .method(
            "__construct(string $type, iterable $applicators)",
            constructor,
        )
        .method(
            "applyTaxes(OrderInterface $order, ZoneInterface $zone): void",
            apply_taxes,
        )
        .method(
            "supports(OrderInterface $order, ZoneInterface $zone): bool",
            supports,
        )
        .getter("getType(): string", "type")
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("type", args[0].clone())?;
    let applicators = &args[1];
    assert::all_is_instance_of(&[
        applicators,
        &Value::from(r"Sylius\Component\Core\Taxation\Applicator\OrderTaxesApplicatorInterface"),
    ])?;
    this.set("applicators", applicators.clone())?;
    Ok(Value::Null)
}

/// `applyTaxes()`.
fn apply_taxes(this: &Value, args: &[Value]) -> Outcome {
    let order = &args[0];
    let zone = &args[1];
    for (_, applicator) in this.get("applicators")?.pairs()? {
        applicator.call("apply", &[order, zone])?;
    }
    Ok(Value::Null)
}

/// `supports()`.
fn supports(this: &Value, args: &[Value]) -> Outcome {
    let order = &args[0];
    let channel = order.call("getChannel", &[])?;
    assert::is_instance_of(&[
        &channel,
        &Value::from(r"Sylius\Component\Core\Model\ChannelInterface"),
    ])?;
    Ok(Value::from(same(
        &channel.call("getTaxCalculationStrategy", &[])?,
        &this.get("type")?,
    )))
}
