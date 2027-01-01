//! `AdjustmentFactory`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Order/Factory/AdjustmentFactory.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Order\Factory\AdjustmentFactory";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[
            r"Sylius\Component\Order\Factory\AdjustmentFactoryInterface",
            r"Sylius\Resource\Factory\FactoryInterface",
        ])
        .import(&[
            r"Sylius\Component\Order\Model\AdjustmentInterface",
            r"Sylius\Resource\Factory\FactoryInterface",
        ])
        .property("private FactoryInterface $adjustmentFactory")
        .method(
            "__construct(FactoryInterface $adjustmentFactory)",
            constructor,
        )
        .method("createNew(): AdjustmentInterface", create_new)
        .method(
            "createWithData(\
                 string $type, string $label, int $amount, bool $neutral = false, array \
                 $details = []): AdjustmentInterface",
            create_with_data,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("adjustmentFactory", args[0].clone())?;
    Ok(Value::Null)
}

/// `createNew()`.
fn create_new(this: &Value, _: &[Value]) -> Outcome {
    this.get("adjustmentFactory")?.call("createNew", &[])
}

/// `createWithData()`.
fn create_with_data(this: &Value, args: &[Value]) -> Outcome {
    let type_ = &args[0];
    let label = &args[1];
    let amount = &args[2];
    let neutral = &args[3];
    let details = &args[4];
    let adjustment = this.call("createNew", &[])?;
    adjustment.call("setType", &[type_])?;
    adjustment.call("setLabel", &[label])?;
    adjustment.call("setAmount", &[amount])?;
    adjustment.call("setNeutral", &[neutral])?;
    adjustment.call("setDetails", &[details])?;
    Ok(adjustment)
}
