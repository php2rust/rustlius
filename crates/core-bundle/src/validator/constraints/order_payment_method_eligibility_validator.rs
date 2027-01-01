//! `OrderPaymentMethodEligibilityValidator`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/Validator/Constraints/OrderPaymentMethodEligibilityValidator.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str =
    r"Sylius\Bundle\CoreBundle\Validator\Constraints\OrderPaymentMethodEligibilityValidator";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Symfony\Component\Validator\ConstraintValidator")
        .import(&[r"Symfony\Component\Validator\Constraint"])
        .method(
            "validate(mixed $value, Constraint $constraint): void",
            validate,
        )
        .register();
}

/// `validate()`.
fn validate(this: &Value, args: &[Value]) -> Outcome {
    let value = &args[0];
    let constraint = &args[1];
    assert::is_instance_of(&[
        value,
        &Value::from(r"Sylius\Component\Core\Model\OrderInterface"),
    ])?;
    assert::is_instance_of(&[
        constraint,
        &Value::from(
            r"Sylius\Bundle\CoreBundle\Validator\Constraints\OrderPaymentMethodEligibility",
        ),
    ])?;
    let channel = value.call("getChannel", &[])?;
    assert::not_null(&[&channel])?;
    let payments = value.call("getPayments", &[])?;
    for (_, payment) in payments.pairs()? {
        let payment_method = payment.call("getMethod", &[])?;
        if payment_method.is_null() {
            continue;
        }
        if !payment
            .call("getMethod", &[])?
            .call("isEnabled", &[])?
            .is_truthy()
            || !payment_method.call("hasChannel", &[&channel])?.is_truthy()
        {
            this.get("context")?.call("addViolation", &[&constraint.get("message")?, &Value::from(php_array!["%paymentMethodName%" => payment.call("getMethod", &[])?.call("getName", &[])?])])?;
        }
    }
    Ok(Value::Null)
}
