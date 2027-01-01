//! `CustomerIpAssigner`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/Assigner/CustomerIpAssigner.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\CoreBundle\Assigner\CustomerIpAssigner";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Bundle\CoreBundle\Assigner\IpAssignerInterface"])
        .import(&[
            r"Sylius\Component\Core\Model\OrderInterface",
            r"Symfony\Component\HttpFoundation\Request",
        ])
        .method(
            "assign(OrderInterface $order, Request $request): void",
            assign,
        )
        .register();
}

/// `assign()`.
fn assign(_: &Value, args: &[Value]) -> Outcome {
    let order = &args[0];
    let request = &args[1];
    order.call("setCustomerIp", &[&request.call("getClientIp", &[])?])?;
    Ok(Value::Null)
}
