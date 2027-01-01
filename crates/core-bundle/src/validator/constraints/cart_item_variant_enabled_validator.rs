//! `CartItemVariantEnabledValidator`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/Validator/Constraints/CartItemVariantEnabledValidator.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str =
    r"Sylius\Bundle\CoreBundle\Validator\Constraints\CartItemVariantEnabledValidator";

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
    if !constraint.is_a(r"Sylius\Bundle\CoreBundle\Validator\Constraints\CartItemVariantEnabled") {
        return Err(php::exception(
            r"Symfony\Component\Validator\Exception\UnexpectedTypeException",
            &[
                constraint,
                &Value::from(
                    r"Sylius\Bundle\CoreBundle\Validator\Constraints\CartItemVariantEnabled",
                ),
            ],
        )?);
    }
    if !value.is_a(r"Sylius\Bundle\OrderBundle\Controller\AddToCartCommandInterface") {
        return Err(php::exception(
            r"Symfony\Component\Validator\Exception\UnexpectedValueException",
            &[
                value,
                &Value::from(r"Sylius\Bundle\OrderBundle\Controller\AddToCartCommandInterface"),
            ],
        )?);
    }
    let cart_item = value.call("getCartItem", &[])?;
    let variant = cart_item.call("getVariant", &[])?;
    if variant.is_null() {
        return Ok(Value::Null);
    }
    if !variant.call("isEnabled", &[])?.is_truthy() {
        this.get("context")?
            .call("buildViolation", &[&constraint.get("message")?])?
            .call(
                "setParameter",
                &[
                    &Value::from("%variantName%"),
                    &variant.call("getInventoryName", &[])?,
                ],
            )?
            .call("atPath", &[&Value::from("cartItem.variant")])?
            .call("addViolation", &[])?;
    }
    Ok(Value::Null)
}
