//! `CreateLogEntryOnPriceChangeObserver`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/PriceHistory/EntityObserver/CreateLogEntryOnPriceChangeObserver.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str =
    r"Sylius\Bundle\CoreBundle\PriceHistory\EntityObserver\CreateLogEntryOnPriceChangeObserver";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[
            r"Sylius\Bundle\CoreBundle\PriceHistory\EntityObserver\EntityObserverInterface",
        ])
        .import(&[r"Sylius\Bundle\CoreBundle\PriceHistory\Logger\PriceChangeLoggerInterface"])
        .property("private PriceChangeLoggerInterface $priceChangeLogger")
        .method(
            "__construct(PriceChangeLoggerInterface $priceChangeLogger)",
            constructor,
        )
        .method("onChange(object $entity): void", on_change)
        .method("supports(object $entity): bool", supports)
        .method("observedFields(): array", observed_fields)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("priceChangeLogger", args[0].clone())?;
    Ok(Value::Null)
}

/// `onChange()`.
fn on_change(this: &Value, args: &[Value]) -> Outcome {
    let entity = &args[0];
    assert::is_instance_of(&[
        entity,
        &Value::from(r"Sylius\Component\Core\Model\ChannelPricingInterface"),
    ])?;
    this.get("priceChangeLogger")?.call("log", &[entity])?;
    Ok(Value::Null)
}

/// `supports()`.
fn supports(_: &Value, args: &[Value]) -> Outcome {
    let entity = &args[0];
    Ok(Value::from(
        entity.is_a(r"Sylius\Component\Core\Model\ChannelPricingInterface")
            && !entity.call("getPrice", &[])?.is_null(),
    ))
}

/// `observedFields()`.
fn observed_fields(_: &Value, _: &[Value]) -> Outcome {
    Ok(Value::from(php_array!["price", "originalPrice"]))
}
