//! `CanPaymentMethodBeChanged`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ApiBundle/Validator/Constraints/CanPaymentMethodBeChanged.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\ApiBundle\Validator\Constraints\CanPaymentMethodBeChanged";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Symfony\Component\Validator\Constraint")
        .method("validatedBy(): string", validated_by)
        .method("getTargets(): string", get_targets)
        .register();
}

/// `validatedBy()`.
fn validated_by(_: &Value, _: &[Value]) -> Outcome {
    Ok("sylius_api_validator_can_payment_method_be_changed".into())
}

/// `getTargets()`.
fn get_targets(_: &Value, _: &[Value]) -> Outcome {
    Ok("class".into())
}
