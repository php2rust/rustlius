//! `ProductImageVariantsBelongToOwnerValidator`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/Validator/Constraints/ProductImageVariantsBelongToOwnerValidator.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str =
    r"Sylius\Bundle\CoreBundle\Validator\Constraints\ProductImageVariantsBelongToOwnerValidator";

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
        &Value::from(r"Sylius\Component\Core\Model\ProductImageInterface"),
    ])?;
    assert::is_instance_of(&[
        constraint,
        &Value::from(
            r"Sylius\Bundle\CoreBundle\Validator\Constraints\ProductImageVariantsBelongToOwner",
        ),
    ])?;
    let owner = value.call("getOwner", &[])?;
    for (_, product_variant) in value.call("getProductVariants", &[])?.pairs()? {
        if !owner.call("hasVariant", &[&product_variant])?.is_truthy() {
            this.get("context")?.call("addViolation", &[&constraint.get("message")?, &Value::from(php_array!["%productVariantCode%" => product_variant.call("getCode", &[])?, "%ownerCode%" => owner.call("getCode", &[])?])])?;
        }
    }
    Ok(Value::Null)
}
