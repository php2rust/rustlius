//! `OrderProductEligibilityValidator`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/Validator/Constraints/OrderProductEligibilityValidator.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str =
    r"Sylius\Bundle\CoreBundle\Validator\Constraints\OrderProductEligibilityValidator";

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
        &Value::from(r"Sylius\Bundle\CoreBundle\Validator\Constraints\OrderProductEligibility"),
    ])?;
    let order_items = value.call("getItems", &[])?;
    let channel = value.call("getChannel", &[])?;
    for (_, order_item) in order_items.pairs()? {
        if !order_item
            .call("getVariant", &[])?
            .call("isEnabled", &[])?
            .is_truthy()
        {
            this.get("context")?.call("addViolation", &[&constraint.get("message")?, &Value::from(php_array!["%productName%" => order_item.call("getVariant", &[])?.call("getName", &[])?])])?;
        } else if !order_item
            .call("getProduct", &[])?
            .call("isEnabled", &[])?
            .is_truthy()
        {
            this.get("context")?.call("addViolation", &[&constraint.get("message")?, &Value::from(php_array!["%productName%" => order_item.call("getProduct", &[])?.call("getName", &[])?])])?;
        } else if !channel.is_null()
            && !order_item
                .call("getProduct", &[])?
                .call("hasChannel", &[&channel])?
                .is_truthy()
        {
            this.get("context")?.call("addViolation", &[&constraint.get("message")?, &Value::from(php_array!["%productName%" => order_item.call("getProduct", &[])?.call("getName", &[])?])])?;
        }
    }
    Ok(Value::Null)
}
