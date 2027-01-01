//! `ValidTextAttributeConfigurationValidator`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/AttributeBundle/Validator/Constraints/ValidTextAttributeConfigurationValidator.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str =
    r"Sylius\Bundle\AttributeBundle\Validator\Constraints\ValidTextAttributeConfigurationValidator";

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
#[expect(clippy::useless_let_if_seq, reason = "the same steps as in PHP")]
fn validate(this: &Value, args: &[Value]) -> Outcome {
    let value = &args[0];
    let constraint = &args[1];
    assert::is_instance_of(&[
        value,
        &Value::from(r"Sylius\Component\Attribute\Model\AttributeInterface"),
    ])?;
    assert::is_instance_of(&[
        constraint,
        &Value::from(
            r"Sylius\Bundle\AttributeBundle\Validator\Constraints\ValidTextAttributeConfiguration",
        ),
    ])?;
    if !same(&Value::from("text"), &value.call("getType", &[])?) {
        return Ok(Value::Null);
    }
    let configuration = value.call("getConfiguration", &[])?;
    let mut min = Value::Null;
    if configuration.item(&Value::from("min"))?.is_truthy() {
        min = configuration.item(&Value::from("min"))?;
    }
    let mut max = Value::Null;
    if configuration.item(&Value::from("max"))?.is_truthy() {
        max = configuration.item(&Value::from("max"))?;
    }
    if !min.is_null() && !max.is_null() && ops::less(&max, &min) {
        this.get("context")?
            .call("addViolation", &[&constraint.get("message")?])?;
    }
    Ok(Value::Null)
}
