//! `GatewayFactoryCommandProvider`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/PaymentBundle/CommandProvider/GatewayFactoryCommandProvider.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str =
    r"Sylius\Bundle\PaymentBundle\CommandProvider\GatewayFactoryCommandProvider";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Sylius\Bundle\PaymentBundle\CommandProvider\AbstractServiceCommandProvider")
        .import(&[
            r"Sylius\Bundle\PaymentBundle\Checker\PaymentRequestDuplicationCheckerInterface",
            r"Sylius\Bundle\PaymentBundle\Provider\GatewayFactoryNameProviderInterface",
            r"Sylius\Component\Payment\Model\PaymentRequestInterface",
            r"Symfony\Contracts\Service\ServiceProviderInterface",
        ])
        .property(
            "private PaymentRequestDuplicationCheckerInterface $paymentRequestDuplicationChecker",
        )
        .property("private GatewayFactoryNameProviderInterface $gatewayFactoryNameProvider")
        .property("protected ServiceProviderInterface $locator")
        .method(
            "__construct(\
                 PaymentRequestDuplicationCheckerInterface $paymentRequestDuplicationChecker, \
                 GatewayFactoryNameProviderInterface $gatewayFactoryNameProvider, \
                 ServiceProviderInterface $locator)",
            constructor,
        )
        .method(
            "supports(PaymentRequestInterface $paymentRequest): bool",
            supports,
        )
        .method(
            "protected getCommandProviderIndex(PaymentRequestInterface $paymentRequest): string",
            get_command_provider_index,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("paymentRequestDuplicationChecker", args[0].clone())?;
    this.set("gatewayFactoryNameProvider", args[1].clone())?;
    this.set("locator", args[2].clone())?;
    Ok(Value::Null)
}

/// `supports()`.
fn supports(this: &Value, args: &[Value]) -> Outcome {
    let payment_request = &args[0];
    let has_duplicates = this
        .get("paymentRequestDuplicationChecker")?
        .call("hasDuplicates", &[payment_request])?;
    if has_duplicates.is_truthy() {
        return Ok(Value::from(false));
    }
    this.call_of(
        r"Sylius\Bundle\PaymentBundle\CommandProvider\AbstractServiceCommandProvider",
        "supports",
        &[payment_request],
    )
}

/// `getCommandProviderIndex()`.
fn get_command_provider_index(this: &Value, args: &[Value]) -> Outcome {
    let payment_request = &args[0];
    this.get("gatewayFactoryNameProvider")?
        .call("provideFromPaymentRequest", &[payment_request])
}
