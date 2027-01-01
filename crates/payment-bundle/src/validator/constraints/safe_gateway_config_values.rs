//! `SafeGatewayConfigValues`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/PaymentBundle/Validator/Constraints/SafeGatewayConfigValues.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str =
    r"Sylius\Bundle\PaymentBundle\Validator\Constraints\SafeGatewayConfigValues";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Symfony\Component\Validator\Constraint")
        .property("string $forbiddenValueMessage = 'sylius.gateway_config.config.forbidden_value'")
        .method("validatedBy(): string", validated_by)
        .register();
}

/// `validatedBy()`.
fn validated_by(_: &Value, _: &[Value]) -> Outcome {
    Ok("sylius_safe_gateway_config_values_validator".into())
}
