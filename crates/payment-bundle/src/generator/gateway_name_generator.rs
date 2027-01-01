//! `GatewayNameGenerator`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/PaymentBundle/Generator/GatewayNameGenerator.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\PaymentBundle\Generator\GatewayNameGenerator";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Bundle\PaymentBundle\Generator\GatewayNameGeneratorInterface"])
        .import(&[r"Sylius\Component\Payment\Model\PaymentMethodInterface"])
        .method(
            "generate(PaymentMethodInterface $paymentMethod): ?string",
            generate,
        )
        .register();
}

/// `generate()`.
fn generate(_: &Value, args: &[Value]) -> Outcome {
    let payment_method = &args[0];
    let payment_method_code = payment_method.call("getCode", &[])?;
    if payment_method_code.is_null() {
        return Ok(Value::Null);
    }
    php::strtolower(&[&php::str_replace(&[
        &Value::from(php_array![" ", "-", "'"]),
        &Value::from("_"),
        &payment_method_code,
    ])?])
}
