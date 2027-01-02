//! `ResolveNextRouteAction`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/PayumBundle/Action/ResolveNextRouteAction.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\PayumBundle\Action\ResolveNextRouteAction";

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
    let payment = request.call("getFirstModel", &[])?;
    if same(&payment.call("getState", &[])?, &Value::from("completed"))
        || same(&payment.call("getState", &[])?, &Value::from("authorized"))
    {
        request.call(
            "setRouteName",
            &[&Value::from("sylius_shop_order_thank_you")],
        )?;
        return Ok(Value::Null);
    }
    request.call("setRouteName", &[&Value::from("sylius_shop_order_show")])?;
    request.call(
        "setRouteParameters",
        &[&Value::from(
            php_array!["tokenValue" => payment.call("getOrder", &[])?.call("getTokenValue", &[])?],
        )],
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
                .is_a(r"Sylius\Component\Core\Model\PaymentInterface"),
    ))
}
