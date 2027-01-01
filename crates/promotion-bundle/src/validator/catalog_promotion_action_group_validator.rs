//! `CatalogPromotionActionGroupValidator`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/PromotionBundle/Validator/CatalogPromotionActionGroupValidator.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str =
    r"Sylius\Bundle\PromotionBundle\Validator\CatalogPromotionActionGroupValidator";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Symfony\Component\Validator\ConstraintValidator")
        .import(&[r"Symfony\Component\Validator\Constraint"])
        .property("private array $validationGroups")
        .method("__construct(array $validationGroups)", constructor)
        .method(
            "validate(mixed $value, Constraint $constraint): void",
            validate,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("validationGroups", args[0].clone())?;
    Ok(Value::Null)
}

/// `validate()`.
fn validate(this: &Value, args: &[Value]) -> Outcome {
    let value = &args[0];
    let constraint = &args[1];
    if !constraint
        .is_a(r"Sylius\Bundle\PromotionBundle\Validator\Constraints\CatalogPromotionActionGroup")
    {
        return Err(php::exception(
            r"Symfony\Component\Validator\Exception\UnexpectedTypeException",
            &[
                constraint,
                &Value::from(
                    r"Sylius\Bundle\PromotionBundle\Validator\Constraints\CatalogPromotionActionGroup",
                ),
            ],
        )?);
    }
    if !value.is_a(r"Sylius\Component\Promotion\Model\CatalogPromotionActionInterface") {
        return Err(php::exception(
            r"Symfony\Component\Validator\Exception\UnexpectedTypeException",
            &[
                value,
                &Value::from(r"Sylius\Component\Promotion\Model\CatalogPromotionActionInterface"),
            ],
        )?);
    }
    let type_ = value.call("getType", &[])?;
    if type_.is_null() || same(&Value::from(""), &type_) {
        return Ok(Value::Null);
    }
    let validator = this
        .get("context")?
        .call("getValidator", &[])?
        .call("inContext", &[&this.get("context")?])?;
    let groups = match this.get("validationGroups")?.item(&type_)? {
        Value::Null => Value::Null,
        value => value,
    };
    if groups.is_null() {
        return Ok(Value::Null);
    }
    validator.call("validate", &[value, &Value::Null, &groups])?;
    Ok(Value::Null)
}
