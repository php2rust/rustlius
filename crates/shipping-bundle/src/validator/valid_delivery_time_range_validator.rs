//! `ValidDeliveryTimeRangeValidator`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ShippingBundle/Validator/ValidDeliveryTimeRangeValidator.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\ShippingBundle\Validator\ValidDeliveryTimeRangeValidator";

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
    if !constraint.is_a(r"Sylius\Bundle\ShippingBundle\Validator\Constraint\ValidDeliveryTimeRange")
    {
        return Err(php::exception(
            r"Symfony\Component\Validator\Exception\UnexpectedTypeException",
            &[
                constraint,
                &Value::from(
                    r"Sylius\Bundle\ShippingBundle\Validator\Constraint\ValidDeliveryTimeRange",
                ),
            ],
        )?);
    }
    if !value.is_a(r"Sylius\Component\Shipping\Model\ShippingMethodInterface") {
        return Err(php::exception(
            r"Symfony\Component\Validator\Exception\UnexpectedValueException",
            &[
                value,
                &Value::from(r"Sylius\Component\Shipping\Model\ShippingMethodInterface"),
            ],
        )?);
    }
    let min = value.call("getMinDeliveryTimeDays", &[])?;
    let max = value.call("getMaxDeliveryTimeDays", &[])?;
    if !min.is_null() && !max.is_null() && ops::less(&max, &min) {
        this.get("context")?
            .call("buildViolation", &[&constraint.get("message")?])?
            .call("atPath", &[&Value::from("maxDeliveryTimeDays")])?
            .call("addViolation", &[])?;
    }
    Ok(Value::Null)
}
