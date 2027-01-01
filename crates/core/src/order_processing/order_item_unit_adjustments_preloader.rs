//! `OrderItemUnitAdjustmentsPreloader`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Core/OrderProcessing/OrderItemUnitAdjustmentsPreloader.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Core\OrderProcessing\OrderItemUnitAdjustmentsPreloader";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Component\Order\Processor\OrderProcessorInterface"])
        .import(&[
            r"Sylius\Component\Core\Repository\OrderItemUnitRepositoryInterface",
            r"Sylius\Component\Order\Model\OrderInterface",
        ])
        .property("private OrderItemUnitRepositoryInterface $orderItemUnitRepository")
        .method(
            "__construct(OrderItemUnitRepositoryInterface $orderItemUnitRepository)",
            constructor,
        )
        .method("process(OrderInterface $order): void", process)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("orderItemUnitRepository", args[0].clone())?;
    Ok(Value::Null)
}

/// `process()`.
fn process(this: &Value, args: &[Value]) -> Outcome {
    let order = &args[0];
    if !order.call("canBeProcessed", &[])?.is_truthy() {
        return Ok(Value::Null);
    }
    let mut units = Value::from(PhpArray::new());
    for (_, item) in order.call("getItems", &[])?.pairs()? {
        for (_, unit) in item.call("getUnits", &[])?.pairs()? {
            if unit.call("getId", &[])?.is_null() {
                continue;
            }
            php::assign(&mut units, &[None], unit.clone())?;
        }
    }
    this.get("orderItemUnitRepository")?
        .call("preloadAdjustments", &[&units])?;
    Ok(Value::Null)
}
