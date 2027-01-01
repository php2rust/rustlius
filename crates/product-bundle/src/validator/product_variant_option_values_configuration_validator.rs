//! `ProductVariantOptionValuesConfigurationValidator`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ProductBundle/Validator/ProductVariantOptionValuesConfigurationValidator.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str =
    r"Sylius\Bundle\ProductBundle\Validator\ProductVariantOptionValuesConfigurationValidator";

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
        &Value::from(r"Sylius\Component\Product\Model\ProductVariantInterface"),
    ])?;
    assert::is_instance_of(&[
        constraint,
        &Value::from(
            r"Sylius\Bundle\ProductBundle\Validator\Constraint\ProductVariantOptionValuesConfiguration",
        ),
    ])?;
    let product = value.call("getProduct", &[])?;
    if product.is_null() || !product.call("hasOptions", &[])?.is_truthy() {
        return Ok(Value::Null);
    }
    let required_option_codes = php::array_map(&[
        &php::closure(move |args| {
            let product_option = &args[0];
            product_option.call("getCode", &[])
        }),
        &product.call("getOptions", &[])?.call("toArray", &[])?,
    ])?;
    let variant_option_codes = php::array_map(&[
        &php::closure(move |args| {
            let product_option_value = &args[0];
            product_option_value.call("getOptionCode", &[])
        }),
        &value.call("getOptionValues", &[])?.call("toArray", &[])?,
    ])?;
    if php::array_diff(&[&required_option_codes, &variant_option_codes])?.is_truthy() {
        this.get("context")?
            .call("addViolation", &[&constraint.get("message")?])?;
    }
    Ok(Value::Null)
}
