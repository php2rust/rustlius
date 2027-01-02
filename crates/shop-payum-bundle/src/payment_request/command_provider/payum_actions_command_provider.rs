//! `PayumActionsCommandProvider`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/PayumBundle/PaymentRequest/CommandProvider/PayumActionsCommandProvider.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str =
    r"Sylius\Bundle\PayumBundle\PaymentRequest\CommandProvider\PayumActionsCommandProvider";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Sylius\Bundle\PaymentBundle\CommandProvider\AbstractServiceCommandProvider")
        .import(&[
            r"Sylius\Bundle\PaymentBundle\CommandProvider\AbstractServiceCommandProvider",
            r"Sylius\Component\Payment\Model\PaymentRequestInterface",
            r"Symfony\Contracts\Service\ServiceProviderInterface",
        ])
        .property("private AbstractServiceCommandProvider $decoratedActionsCommandProvider")
        .property("protected ServiceProviderInterface $locator")
        .method(
            "__construct(\
                 AbstractServiceCommandProvider $decoratedActionsCommandProvider, \
                 ServiceProviderInterface $locator)",
            constructor,
        )
        .method(
            "protected getCommandProviderIndex(PaymentRequestInterface $paymentRequest): string",
            get_command_provider_index,
        )
        .method(
            "provide(PaymentRequestInterface $paymentRequest): object",
            provide,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("decoratedActionsCommandProvider", args[0].clone())?;
    this.set("locator", args[1].clone())?;
    Ok(Value::Null)
}

/// `getCommandProviderIndex()`.
fn get_command_provider_index(_: &Value, args: &[Value]) -> Outcome {
    let payment_request = &args[0];
    payment_request.call("getAction", &[])
}

/// `provide()`.
fn provide(this: &Value, args: &[Value]) -> Outcome {
    let payment_request = &args[0];
    let gateway_config = payment_request
        .call("getMethod", &[])?
        .call("getGatewayConfig", &[])?;
    Ok(
        if (match match gateway_config.clone() {
            Value::Null => Value::Null,
            object => object.call("getUsePayum", &[])?,
        } {
            Value::Null => Value::from(true),
            value => value,
        })
        .is_truthy()
        {
            this.call_of(
                r"Sylius\Bundle\PaymentBundle\CommandProvider\AbstractServiceCommandProvider",
                "provide",
                &[payment_request],
            )?
        } else {
            this.get("decoratedActionsCommandProvider")?
                .call("provide", &[payment_request])?
        },
    )
}
