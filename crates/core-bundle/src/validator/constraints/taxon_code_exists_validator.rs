//! `TaxonCodeExistsValidator`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/Validator/Constraints/TaxonCodeExistsValidator.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\CoreBundle\Validator\Constraints\TaxonCodeExistsValidator";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Symfony\Component\Validator\ConstraintValidator")
        .import(&[
            r"Sylius\Component\Taxonomy\Repository\TaxonRepositoryInterface",
            r"Symfony\Component\Validator\Constraint",
        ])
        .property("private TaxonRepositoryInterface $taxonRepository")
        .method(
            "__construct(TaxonRepositoryInterface $taxonRepository)",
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
    this.set("taxonRepository", args[0].clone())?;
    Ok(Value::Null)
}

/// `validate()`.
fn validate(this: &Value, args: &[Value]) -> Outcome {
    let value = &args[0];
    let constraint = &args[1];
    if !constraint.is_a(r"Sylius\Bundle\CoreBundle\Validator\Constraints\TaxonCodeExists") {
        return Err(php::exception(
            r"Symfony\Component\Validator\Exception\UnexpectedTypeException",
            &[
                constraint,
                &Value::from(r"Sylius\Bundle\CoreBundle\Validator\Constraints\TaxonCodeExists"),
            ],
        )?);
    }
    if !value.is_truthy() {
        return Ok(Value::Null);
    }
    if this
        .get("taxonRepository")?
        .call(
            "findOneBy",
            &[&Value::from(php_array!["code" => value.clone()])],
        )?
        .is_null()
    {
        this.get("context")?
            .call("buildViolation", &[&constraint.get("message")?])?
            .call("setParameter", &[&Value::from("{{ code }}"), value])?
            .call("addViolation", &[])?;
    }
    Ok(Value::Null)
}
