//! `OrderPricesRecalculator`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Core/OrderProcessing/OrderPricesRecalculator.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Core\OrderProcessing\OrderPricesRecalculator";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Component\Order\Processor\OrderProcessorInterface"])
        .import(&[
            r"Sylius\Component\Core\Calculator\ProductVariantPricesCalculatorInterface",
            r"Sylius\Component\Order\Model\OrderInterface",
        ])
        .property("private ProductVariantPricesCalculatorInterface $productVariantPricesCalculator")
        .method(
            "__construct(ProductVariantPricesCalculatorInterface $productVariantPricesCalculator)",
            constructor,
        )
        .method("process(OrderInterface $order): void", process)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("productVariantPricesCalculator", args[0].clone())?;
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
    let channel = order.call("getChannel", &[])?;
    for (_, item) in order.call("getItems", &[])?.pairs()? {
        if item.call("isImmutable", &[])?.is_truthy() {
            continue;
        }
        item.call(
            "setUnitPrice",
            &[&this.get("productVariantPricesCalculator")?.call(
                "calculate",
                &[
                    &item.call("getVariant", &[])?,
                    &Value::from(php_array!["channel" => channel.clone()]),
                ],
            )?],
        )?;
        item.call(
            "setOriginalUnitPrice",
            &[&this.get("productVariantPricesCalculator")?.call(
                "calculateOriginal",
                &[
                    &item.call("getVariant", &[])?,
                    &Value::from(php_array!["channel" => channel.clone()]),
                ],
            )?],
        )?;
    }
    Ok(Value::Null)
}
