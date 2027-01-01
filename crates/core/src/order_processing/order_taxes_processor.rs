//! `OrderTaxesProcessor`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Core/OrderProcessing/OrderTaxesProcessor.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Core\OrderProcessing\OrderTaxesProcessor";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Component\Order\Processor\OrderProcessorInterface"])
        .import(&[
            r"Sylius\Component\Addressing\Matcher\ZoneMatcherInterface",
            r"Sylius\Component\Addressing\Model\ZoneInterface",
            r"Sylius\Component\Core\Provider\ZoneProviderInterface",
            r"Sylius\Component\Core\Resolver\TaxationAddressResolverInterface",
            r"Sylius\Component\Order\Model\OrderInterface",
            r"Sylius\Component\Registry\PrioritizedServiceRegistryInterface",
        ])
        .property("private ZoneProviderInterface $defaultTaxZoneProvider")
        .property("private ZoneMatcherInterface $zoneMatcher")
        .property("private PrioritizedServiceRegistryInterface $strategyRegistry")
        .property("private TaxationAddressResolverInterface $taxationAddressResolver")
        .method(
            "__construct(\
                 ZoneProviderInterface $defaultTaxZoneProvider, ZoneMatcherInterface \
                 $zoneMatcher, PrioritizedServiceRegistryInterface $strategyRegistry, \
                 TaxationAddressResolverInterface $taxationAddressResolver)",
            constructor,
        )
        .method("process(OrderInterface $order): void", process)
        .method(
            "private getTaxZone(\
                 \\Sylius\\Component\\Core\\Model\\OrderInterface $order): ?ZoneInterface",
            get_tax_zone,
        )
        .method(
            r"private clearTaxes(\Sylius\Component\Core\Model\OrderInterface $order): void",
            clear_taxes,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("defaultTaxZoneProvider", args[0].clone())?;
    this.set("zoneMatcher", args[1].clone())?;
    this.set("strategyRegistry", args[2].clone())?;
    this.set("taxationAddressResolver", args[3].clone())?;
    Ok(Value::Null)
}

/// `process()`.
fn process(this: &Value, args: &[Value]) -> Outcome {
    let order = &args[0];
    assert::is_instance_of(&[
        order,
        &Value::from(r"Sylius\Component\Core\Model\OrderInterface"),
    ])?;
    if !order.call("canBeProcessed", &[])?.is_truthy() {
        return Ok(Value::Null);
    }
    this.call("clearTaxes", &[order])?;
    if order.call("isEmpty", &[])?.is_truthy() {
        return Ok(Value::Null);
    }
    let zone = this.call("getTaxZone", &[order])?;
    if zone.is_null() {
        return Ok(Value::Null);
    }
    for (_, strategy) in this.get("strategyRegistry")?.call("all", &[])?.pairs()? {
        if strategy.call("supports", &[order, &zone])?.is_truthy() {
            strategy.call("applyTaxes", &[order, &zone])?;
            return Ok(Value::Null);
        }
    }
    Err(php::exception(
        r"Sylius\Component\Core\Taxation\Exception\UnsupportedTaxCalculationStrategyException",
        &[],
    )?)
}

/// `getTaxZone()`.
#[expect(clippy::useless_let_if_seq, reason = "the same steps as in PHP")]
fn get_tax_zone(this: &Value, args: &[Value]) -> Outcome {
    let order = &args[0];
    let taxation_address = this
        .get("taxationAddressResolver")?
        .call("getTaxationAddressFromOrder", &[order])?;
    let mut zone = Value::Null;
    if !taxation_address.is_null() {
        zone = this
            .get("zoneMatcher")?
            .call("match", &[&taxation_address, &Value::from("tax")])?;
    }
    Ok(match zone {
        value if value.is_truthy() => value,
        _ => this
            .get("defaultTaxZoneProvider")?
            .call("getZone", &[order])?,
    })
}

/// `clearTaxes()`.
fn clear_taxes(_: &Value, args: &[Value]) -> Outcome {
    let order = &args[0];
    order.call("removeAdjustments", &[&Value::from("tax")])?;
    for (_, item) in order.call("getItems", &[])?.pairs()? {
        item.call("removeAdjustmentsRecursively", &[&Value::from("tax")])?;
    }
    for (_, shipment) in order.call("getShipments", &[])?.pairs()? {
        shipment.call("removeAdjustments", &[&Value::from("tax")])?;
    }
    Ok(Value::Null)
}
