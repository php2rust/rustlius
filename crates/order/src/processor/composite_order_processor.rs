//! `CompositeOrderProcessor`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Order/Processor/CompositeOrderProcessor.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Order\Processor\CompositeOrderProcessor";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Component\Order\Processor\OrderProcessorInterface"])
        .import(&[
            r"Laminas\Stdlib\PriorityQueue",
            r"Sylius\Component\Order\Model\OrderInterface",
        ])
        .property("private PriorityQueue $orderProcessors")
        .method("__construct()", constructor)
        .method(
            "addProcessor(OrderProcessorInterface $orderProcessor, int $priority = 0): void",
            add_processor,
        )
        .method("process(OrderInterface $order): void", process)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, _: &[Value]) -> Outcome {
    this.set(
        "orderProcessors",
        construct(r"Laminas\Stdlib\PriorityQueue", &[])?,
    )?;
    Ok(Value::Null)
}

/// `addProcessor()`.
fn add_processor(this: &Value, args: &[Value]) -> Outcome {
    let order_processor = &args[0];
    let priority = &args[1];
    this.get("orderProcessors")?
        .call("insert", &[order_processor, priority])?;
    Ok(Value::Null)
}

/// `process()`.
fn process(this: &Value, args: &[Value]) -> Outcome {
    let order = &args[0];
    for (_, order_processor) in this.get("orderProcessors")?.pairs()? {
        order_processor.call("process", &[order])?;
    }
    Ok(Value::Null)
}
