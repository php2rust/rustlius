//! `OrderNumberAssigner`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/OrderBundle/NumberAssigner/OrderNumberAssigner.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\OrderBundle\NumberAssigner\OrderNumberAssigner";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Bundle\OrderBundle\NumberAssigner\OrderNumberAssignerInterface"])
        .import(&[
            r"Sylius\Bundle\OrderBundle\NumberGenerator\OrderNumberGeneratorInterface",
            r"Sylius\Component\Order\Model\OrderInterface",
        ])
        .property("private OrderNumberGeneratorInterface $numberGenerator")
        .method(
            "__construct(OrderNumberGeneratorInterface $numberGenerator)",
            constructor,
        )
        .method("assignNumber(OrderInterface $order): void", assign_number)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("numberGenerator", args[0].clone())?;
    Ok(Value::Null)
}

/// `assignNumber()`.
fn assign_number(this: &Value, args: &[Value]) -> Outcome {
    let order = &args[0];
    if !order.call("getNumber", &[])?.is_null() {
        return Ok(Value::Null);
    }
    order.call(
        "setNumber",
        &[&this.get("numberGenerator")?.call("generate", &[order])?],
    )?;
    Ok(Value::Null)
}
