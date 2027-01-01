//! `OrderPromotionProcessor`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Core/OrderProcessing/OrderPromotionProcessor.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Core\OrderProcessing\OrderPromotionProcessor";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Component\Order\Processor\OrderProcessorInterface"])
        .import(&[
            r"Sylius\Component\Order\Model\OrderInterface",
            r"Sylius\Component\Promotion\Processor\PromotionProcessorInterface",
        ])
        .property("private PromotionProcessorInterface $promotionProcessor")
        .method(
            "__construct(PromotionProcessorInterface $promotionProcessor)",
            constructor,
        )
        .method("process(OrderInterface $order): void", process)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("promotionProcessor", args[0].clone())?;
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
    this.get("promotionProcessor")?.call("process", &[order])?;
    Ok(Value::Null)
}
