//! `GatewayFactoryExistsValidator`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/PaymentBundle/Validator/Constraints/GatewayFactoryExistsValidator.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str =
    r"Sylius\Bundle\PaymentBundle\Validator\Constraints\GatewayFactoryExistsValidator";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Symfony\Component\Validator\ConstraintValidator")
        .import(&[r"Symfony\Component\Validator\Constraint"])
        .property("private array $factoryNames")
        .method("__construct(array $factoryNames)", constructor)
        .method("validate($value, Constraint $constraint): void", validate)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("factoryNames", args[0].clone())?;
    Ok(Value::Null)
}

/// `validate()`.
fn validate(this: &Value, args: &[Value]) -> Outcome {
    let value = &args[0];
    let constraint = &args[1];
    if !constraint.is_a(r"Sylius\Bundle\PaymentBundle\Validator\Constraints\GatewayFactoryExists") {
        return Err(php::exception(
            r"Symfony\Component\Validator\Exception\UnexpectedTypeException",
            &[
                constraint,
                &Value::from(
                    r"Sylius\Bundle\PaymentBundle\Validator\Constraints\GatewayFactoryExists",
                ),
            ],
        )?);
    }
    if value.is_null() || same(value, &Value::from("")) {
        return Ok(Value::Null);
    }
    if !php::in_array(&[
        value,
        &php::array_keys(&[&this.get("factoryNames")?])?,
        &Value::from(true),
    ])?
    .is_truthy()
    {
        this.get("context")?
            .call(
                "buildViolation",
                &[&constraint.get("invalidGatewayFactoryMessage")?],
            )?
            .call(
                "setParameter",
                &[
                    &Value::from("{{ available_factories }}"),
                    &php::implode(&[
                        &Value::from(", "),
                        &php::array_keys(&[&this.get("factoryNames")?])?,
                    ])?,
                ],
            )?
            .call("addViolation", &[])?;
    }
    Ok(Value::Null)
}
