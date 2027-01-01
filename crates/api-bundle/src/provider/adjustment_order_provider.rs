//! `AdjustmentOrderProvider`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ApiBundle/Provider/AdjustmentOrderProvider.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\ApiBundle\Provider\AdjustmentOrderProvider";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Bundle\ApiBundle\Provider\AdjustmentOrderProviderInterface"])
        .import(&[
            r"Sylius\Component\Core\Model\AdjustmentInterface",
            r"Sylius\Component\Order\Model\OrderInterface",
        ])
        .method(
            "provide(AdjustmentInterface $adjustment): ?OrderInterface",
            provide,
        )
        .register();
}

/// `provide()`.
fn provide(_: &Value, args: &[Value]) -> Outcome {
    let adjustment = &args[0];
    {
        let subject = adjustment.clone();
        if loose(
            &subject,
            &Value::from(
                adjustment
                    .call("getAdjustable", &[])?
                    .is_a(r"Sylius\Component\Order\Model\OrderInterface"),
            ),
        ) {
            return adjustment.call("getOrder", &[]);
        } else if loose(
            &subject,
            &Value::from(
                adjustment
                    .call("getAdjustable", &[])?
                    .is_a(r"Sylius\Component\Core\Model\OrderItemInterface"),
            ),
        ) {
            return adjustment.call("getOrderItem", &[])?.call("getOrder", &[]);
        } else if loose(
            &subject,
            &Value::from(
                adjustment
                    .call("getAdjustable", &[])?
                    .is_a(r"Sylius\Component\Core\Model\OrderItemUnitInterface"),
            ),
        ) {
            return adjustment
                .call("getOrderItemUnit", &[])?
                .call("getOrderItem", &[])?
                .call("getOrder", &[]);
        } else {
            return Ok(Value::Null);
        }
    }
}
