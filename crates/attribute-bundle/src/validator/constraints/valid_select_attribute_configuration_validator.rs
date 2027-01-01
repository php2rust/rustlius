//! `ValidSelectAttributeConfigurationValidator`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/AttributeBundle/Validator/Constraints/ValidSelectAttributeConfigurationValidator.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\AttributeBundle\Validator\Constraints\ValidSelectAttributeConfigurationValidator";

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
            r"Sylius\Bundle\AttributeBundle\Validator\Constraints\ValidSelectAttributeConfiguration",
        ),
    ])?;
    if !same(&Value::from("select"), &value.call("getType", &[])?) {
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
    if min.is_null() && max.is_null() {
        return Ok(Value::Null);
    }
    let multiple = match value
        .call("getConfiguration", &[])?
        .item(&Value::from("multiple"))?
    {
        Value::Null => Value::from(false),
        value => value,
    };
    if !multiple.is_truthy() {
        this.get("context")?
            .call("addViolation", &[&constraint.get("messageMultiple")?])?;
        return Ok(Value::Null);
    }
    if !min.is_null() && !max.is_null() && ops::less(&max, &min) {
        this.get("context")?
            .call("addViolation", &[&constraint.get("messageMaxEntries")?])?;
        return Ok(Value::Null);
    }
    let number_of_choices = php::count(&[&value
        .call("getConfiguration", &[])?
        .item(&Value::from("choices"))?])?;
    if !min.is_null() && ops::less(&number_of_choices, &min) {
        this.get("context")?
            .call("addViolation", &[&constraint.get("messageMinEntries")?])?;
    }
    Ok(Value::Null)
}
