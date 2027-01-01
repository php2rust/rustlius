//! `AbstractServiceCommandProvider`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/PaymentBundle/CommandProvider/AbstractServiceCommandProvider.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str =
    r"Sylius\Bundle\PaymentBundle\CommandProvider\AbstractServiceCommandProvider";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS).abstract_class().implements(&[r"Sylius\Bundle\PaymentBundle\CommandProvider\ServiceProviderAwareCommandProviderInterface", r"Sylius\Bundle\PaymentBundle\CommandProvider\PaymentRequestCommandProviderInterface"])
.import(&[r"Sylius\Component\Payment\Model\PaymentRequestInterface", r"Symfony\Contracts\Service\ServiceProviderInterface"])
.property("protected ServiceProviderInterface $locator")
.method("supports(PaymentRequestInterface $paymentRequest): bool", supports)
.method("provide(PaymentRequestInterface $paymentRequest): object", provide)
.method("getCommandProvider(string $index): ?PaymentRequestCommandProviderInterface", get_command_provider)
.method("getCommandProviderIndexes(): array", get_command_provider_indexes)
.method("protected getCommandProviderIndex(PaymentRequestInterface $paymentRequest): string", |_, _| Err(php::abstract_method(r"Sylius\Bundle\PaymentBundle\CommandProvider\AbstractServiceCommandProvider", "getCommandProviderIndex")))
.register();
}

/// `supports()`.
fn supports(this: &Value, args: &[Value]) -> Outcome {
    let payment_request = &args[0];
    let index = this.call("getCommandProviderIndex", &[payment_request])?;
    let http_response_provider = this.call("getCommandProvider", &[&index])?;
    if http_response_provider.is_null() {
        return Ok(Value::from(false));
    }
    http_response_provider.call("supports", &[payment_request])
}

/// `provide()`.
fn provide(this: &Value, args: &[Value]) -> Outcome {
    let payment_request = &args[0];
    let index = this.call("getCommandProviderIndex", &[payment_request])?;
    let command_provider = this.call("getCommandProvider", &[&index])?;
    if command_provider.is_null() {
        return Err(php::exception(
            r"Sylius\Bundle\PaymentBundle\Exception\PaymentRequestNotSupportedException",
            &[&php::sprintf(&[
                &Value::from(
                    "No payment request command provider supported for \"%s\" (command providers \
                 available are: %s).",
                ),
                &index,
                &php::implode(&[
                    &Value::from(", "),
                    &this.call("getCommandProviderIndexes", &[])?,
                ])?,
            ])?],
        )?);
    }
    command_provider.call("provide", &[payment_request])
}

/// `getCommandProvider()`.
fn get_command_provider(this: &Value, args: &[Value]) -> Outcome {
    let index = &args[0];
    if same(
        &Value::from(false),
        &this.get("locator")?.call("has", &[index])?,
    ) {
        return Ok(Value::Null);
    }
    this.get("locator")?.call("get", &[index])
}

/// `getCommandProviderIndexes()`.
fn get_command_provider_indexes(this: &Value, _: &[Value]) -> Outcome {
    php::array_keys(&[&this.get("locator")?.call("getProvidedServices", &[])?])
}
