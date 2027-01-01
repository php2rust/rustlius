//! `ProductVariantCombinationValidator`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ProductBundle/Validator/ProductVariantCombinationValidator.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\ProductBundle\Validator\ProductVariantCombinationValidator";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Symfony\Component\Validator\ConstraintValidator")
        .import(&[
            r"Sylius\Component\Product\Checker\ProductVariantsParityCheckerInterface",
            r"Symfony\Component\Validator\Constraint",
        ])
        .property("private ProductVariantsParityCheckerInterface $variantsParityChecker")
        .method(
            "__construct(ProductVariantsParityCheckerInterface $variantsParityChecker)",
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
    this.set("variantsParityChecker", args[0].clone())?;
    Ok(Value::Null)
}

/// `validate()`.
fn validate(this: &Value, args: &[Value]) -> Outcome {
    let value = &args[0];
    let constraint = &args[1];
    assert::is_instance_of(&[
        constraint,
        &Value::from(r"Sylius\Bundle\ProductBundle\Validator\Constraint\ProductVariantCombination"),
    ])?;
    if !value.is_a(r"Sylius\Component\Product\Model\ProductVariantInterface") {
        return Err(php::exception(
            r"Symfony\Component\Validator\Exception\UnexpectedTypeException",
            &[
                value,
                &Value::from(r"Sylius\Component\Product\Model\ProductVariantInterface"),
            ],
        )?);
    }
    let product = value.call("getProduct", &[])?;
    if product.is_null()
        || !product.call("hasVariants", &[])?.is_truthy()
        || !product.call("hasOptions", &[])?.is_truthy()
    {
        return Ok(Value::Null);
    }
    if this
        .get("variantsParityChecker")?
        .call("checkParity", &[value, &product])?
        .is_truthy()
    {
        this.get("context")?
            .call("addViolation", &[&constraint.get("message")?])?;
    }
    Ok(Value::Null)
}
