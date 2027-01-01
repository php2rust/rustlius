//! `ZoneCodeExistsValidator`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/Validator/Constraints/ZoneCodeExistsValidator.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\CoreBundle\Validator\Constraints\ZoneCodeExistsValidator";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Symfony\Component\Validator\ConstraintValidator")
        .import(&[
            r"Sylius\Resource\Doctrine\Persistence\RepositoryInterface",
            r"Symfony\Component\Validator\Constraint",
        ])
        .property("private RepositoryInterface $zoneRepository")
        .method(
            "__construct(RepositoryInterface $zoneRepository)",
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
    this.set("zoneRepository", args[0].clone())?;
    Ok(Value::Null)
}

/// `validate()`.
fn validate(this: &Value, args: &[Value]) -> Outcome {
    let value = &args[0];
    let constraint = &args[1];
    if !constraint.is_a(r"Sylius\Bundle\CoreBundle\Validator\Constraints\ZoneCodeExists") {
        return Err(php::exception(
            r"Symfony\Component\Validator\Exception\UnexpectedTypeException",
            &[
                constraint,
                &Value::from(r"Sylius\Bundle\CoreBundle\Validator\Constraints\ZoneCodeExists"),
            ],
        )?);
    }
    if !value.is_truthy() {
        return Ok(Value::Null);
    }
    if this
        .get("zoneRepository")?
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
