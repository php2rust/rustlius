//! `ShippingMethodRuleValidator`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ShippingBundle/Validator/ShippingMethodRuleValidator.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\ShippingBundle\Validator\ShippingMethodRuleValidator";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Symfony\Component\Validator\ConstraintValidator")
        .import(&[r"Symfony\Component\Validator\Constraint"])
        .property("private array $ruleTypes")
        .property("private array $validationGroups")
        .method(
            "__construct(array $ruleTypes, array $validationGroups)",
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
    this.set("ruleTypes", args[0].clone())?;
    this.set("validationGroups", args[1].clone())?;
    Ok(Value::Null)
}

/// `validate()`.
fn validate(this: &Value, args: &[Value]) -> Outcome {
    let value = &args[0];
    let constraint = &args[1];
    if !value.is_a(r"Sylius\Component\Shipping\Model\ShippingMethodRuleInterface") {
        return Err(php::exception(
            r"Symfony\Component\Validator\Exception\UnexpectedValueException",
            &[
                value,
                &Value::from(r"Sylius\Component\Shipping\Model\ShippingMethodRuleInterface"),
            ],
        )?);
    }
    if !constraint.is_a(r"Sylius\Bundle\ShippingBundle\Validator\Constraint\ShippingMethodRule") {
        return Err(php::exception(
            r"Symfony\Component\Validator\Exception\UnexpectedTypeException",
            &[
                constraint,
                &Value::from(
                    r"Sylius\Bundle\ShippingBundle\Validator\Constraint\ShippingMethodRule",
                ),
            ],
        )?);
    }
    let type_ = value.call("getType", &[])?;
    if !php::array_key_exists(&[&type_, &this.get("ruleTypes")?])?.is_truthy() {
        this.get("context")?
            .call("buildViolation", &[&constraint.get("invalidTypeMessage")?])?
            .call(
                "setParameter",
                &[
                    &Value::from("{{ available_rule_types }}"),
                    &php::implode(&[
                        &Value::from(", "),
                        &php::array_keys(&[&this.get("ruleTypes")?])?,
                    ])?,
                ],
            )?
            .call("atPath", &[&Value::from("type")])?
            .call("addViolation", &[])?;
        return Ok(Value::Null);
    }
    let groups = match this.get("validationGroups")?.item(&type_)? {
        Value::Null => constraint.get("groups")?,
        value => value,
    };
    let validator = this
        .get("context")?
        .call("getValidator", &[])?
        .call("inContext", &[&this.get("context")?])?;
    validator.call("validate", &[value, &Value::Null, &groups])?;
    Ok(Value::Null)
}
