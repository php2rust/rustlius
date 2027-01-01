//! `SingleValueForProductVariantOptionValidator`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ApiBundle/Validator/Constraints/SingleValueForProductVariantOptionValidator.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str =
    r"Sylius\Bundle\ApiBundle\Validator\Constraints\SingleValueForProductVariantOptionValidator";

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
        &Value::from(r"Sylius\Component\Core\Model\ProductVariantInterface"),
    ])?;
    assert::is_instance_of(&[
        constraint,
        &Value::from(
            r"Sylius\Bundle\ApiBundle\Validator\Constraints\SingleValueForProductVariantOption",
        ),
    ])?;
    let map = php::array_map(&[
        &php::closure(move |args| {
            let product_option_value = &args[0];
            product_option_value.call("getOptionCode", &[])
        }),
        &value.call("getOptionValues", &[])?.call("toArray", &[])?,
    ])?;
    let flipped_map = php::array_flip(&[&map])?;
    if !same(&php::count(&[&map])?, &php::count(&[&flipped_map])?) {
        this.get("context")?
            .call("addViolation", &[&constraint.get("message")?])?;
    }
    Ok(Value::Null)
}
