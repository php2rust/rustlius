//! `ResolveNextRouteAction`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/PayumBundle/Action/Offline/ResolveNextRouteAction.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\PayumBundle\Action\Offline\ResolveNextRouteAction";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Payum\Core\Action\ActionInterface"])
        .method("execute($request): void", execute)
        .method("supports($request): bool", supports)
        .register();
}

/// `execute()`.
fn execute(_: &Value, args: &[Value]) -> Outcome {
    let request = &args[0];
    request.call(
        "setRouteName",
        &[&Value::from("sylius_shop_order_thank_you")],
    )?;
    Ok(Value::Null)
}

/// `supports()`.
fn supports(_: &Value, args: &[Value]) -> Outcome {
    let request = &args[0];
    Ok(Value::from(
        request.is_a(r"Sylius\Bundle\PayumBundle\Request\ResolveNextRoute")
            && request
                .call("getFirstModel", &[])?
                .is_a(r"Sylius\Component\Payment\Model\PaymentInterface"),
    ))
}
