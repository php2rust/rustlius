//! `UniqueSimpleProductCodeValidator`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ProductBundle/Validator/UniqueSimpleProductCodeValidator.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\ProductBundle\Validator\UniqueSimpleProductCodeValidator";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Symfony\Component\Validator\ConstraintValidator")
        .import(&[
            r"Sylius\Component\Product\Repository\ProductVariantRepositoryInterface",
            r"Symfony\Component\Validator\Constraint",
        ])
        .property("private ProductVariantRepositoryInterface $productVariantRepository")
        .method(
            "__construct(ProductVariantRepositoryInterface $productVariantRepository)",
            constructor,
        )
        .method(
            "validate(mixed $value, Constraint $constraint): void",
            validate,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("productVariantRepository", args[0].clone())?;
    Ok(Value::Null)
}

/// `validate()`.
fn validate(this: &Value, args: &[Value]) -> Outcome {
    let value = &args[0];
    let constraint = &args[1];
    assert::is_instance_of(&[
        constraint,
        &Value::from(r"Sylius\Bundle\ProductBundle\Validator\Constraint\UniqueSimpleProductCode"),
    ])?;
    if !value.is_a(r"Sylius\Component\Product\Model\ProductInterface") {
        return Err(php::exception(
            r"Symfony\Component\Validator\Exception\UnexpectedTypeException",
            &[
                value,
                &Value::from(r"Sylius\Component\Product\Model\ProductInterface"),
            ],
        )?);
    }
    if !value.call("isSimple", &[])?.is_truthy() {
        return Ok(Value::Null);
    }
    let existing_product_variant = this.get("productVariantRepository")?.call(
        "findOneBy",
        &[&Value::from(
            php_array!["code" => value.call("getCode", &[])?],
        )],
    )?;
    if !existing_product_variant.is_null()
        && !same(
            &existing_product_variant
                .call("getProduct", &[])?
                .call("getId", &[])?,
            &value.call("getId", &[])?,
        )
    {
        this.get("context")?
            .call("buildViolation", &[&constraint.get("message")?])?
            .call("atPath", &[&Value::from("code")])?
            .call("addViolation", &[])?;
    }
    Ok(Value::Null)
}
