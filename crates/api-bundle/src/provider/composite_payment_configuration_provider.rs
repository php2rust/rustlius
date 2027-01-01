//! `CompositePaymentConfigurationProvider`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ApiBundle/Provider/CompositePaymentConfigurationProvider.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\ApiBundle\Provider\CompositePaymentConfigurationProvider";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[
            r"Sylius\Bundle\ApiBundle\Provider\CompositePaymentConfigurationProviderInterface",
        ])
        .import(&[r"Sylius\Component\Core\Model\PaymentInterface"])
        .property("private iterable $apiPaymentMethodHandlers")
        .method(
            "__construct(iterable $apiPaymentMethodHandlers)",
            constructor,
        )
        .method("provide(PaymentInterface $payment): array", provide)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("apiPaymentMethodHandlers", args[0].clone())?;
    Ok(Value::Null)
}

/// `provide()`.
fn provide(this: &Value, args: &[Value]) -> Outcome {
    let payment = &args[0];
    let payment_method = payment.call("getMethod", &[])?;
    for (_, api_payment_method_handler) in this.get("apiPaymentMethodHandlers")?.pairs()? {
        if api_payment_method_handler
            .call("supports", &[&payment_method])?
            .is_truthy()
        {
            return api_payment_method_handler.call("provideConfiguration", &[payment]);
        }
    }
    Ok(Value::from(PhpArray::new()))
}
