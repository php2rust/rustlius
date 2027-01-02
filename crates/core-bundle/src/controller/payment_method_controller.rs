//! `PaymentMethodController`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/Controller/PaymentMethodController.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\CoreBundle\Controller\PaymentMethodController";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Sylius\Bundle\ResourceBundle\Controller\ResourceController")
        .import(&[
            r"Symfony\Component\HttpFoundation\Request",
            r"Symfony\Component\HttpFoundation\Response",
        ])
        .method(
            "getPaymentGatewaysAction(Request $request, string $template): Response",
            get_payment_gateways_action,
        )
        .register();
}

/// `getPaymentGatewaysAction()`.
fn get_payment_gateways_action(this: &Value, args: &[Value]) -> Outcome {
    let template = &args[1];
    this.call("render", &[template, &Value::from(php_array!["gatewayFactories" => this.call("getParameter", &[&Value::from("sylius.gateway_factories")])?, "metadata" => this.get("metadata")?])])
}
