//! The constants of the classes and the interfaces, for templates and
//! expressions.
//!
//! Upstream: none

use php_class::constants::declare as constants;
use php_class::prelude::Value;

/// Declares the constants.
pub fn declare() {
    constants(
        r"Sylius\Bundle\PaymentBundle\Attribute\AsGatewayConfigurationType",
        &[],
        &[(
            "SERVICE_TAG",
            Value::from("sylius.gateway_configuration_type"),
        )],
    );
    constants(
        r"Sylius\Bundle\PaymentBundle\Attribute\AsNotifyPaymentProvider",
        &[],
        &[(
            "SERVICE_TAG",
            Value::from("sylius.payment_request.payment_notify_provider"),
        )],
    );
    constants(
        r"Sylius\Bundle\PaymentBundle\Attribute\AsPaymentMethodsResolver",
        &[],
        &[("SERVICE_TAG", Value::from("sylius.payment_method_resolver"))],
    );
}
