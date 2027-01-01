//! `OrderAdjustmentsClearer`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Core/OrderProcessing/OrderAdjustmentsClearer.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Core\OrderProcessing\OrderAdjustmentsClearer";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Component\Order\Processor\OrderProcessorInterface"])
        .import(&[r"Sylius\Component\Order\Model\OrderInterface"])
        .property("private array $adjustmentsToRemove")
        .method("__construct(array $adjustmentsToRemove)", constructor)
        .method("process(OrderInterface $order): void", process)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("adjustmentsToRemove", args[0].clone())?;
    Ok(Value::Null)
}

/// `process()`.
fn process(this: &Value, args: &[Value]) -> Outcome {
    let order = &args[0];
    if !order.call("canBeProcessed", &[])?.is_truthy() {
        return Ok(Value::Null);
    }
    for (_, type_) in this.get("adjustmentsToRemove")?.pairs()? {
        order.call("removeAdjustmentsRecursively", &[&type_])?;
    }
    Ok(Value::Null)
}
