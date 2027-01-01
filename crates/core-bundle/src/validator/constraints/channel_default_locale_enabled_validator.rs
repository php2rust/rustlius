//! `ChannelDefaultLocaleEnabledValidator`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/Validator/Constraints/ChannelDefaultLocaleEnabledValidator.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str =
    r"Sylius\Bundle\CoreBundle\Validator\Constraints\ChannelDefaultLocaleEnabledValidator";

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
        constraint,
        &Value::from(r"Sylius\Bundle\CoreBundle\Validator\Constraints\ChannelDefaultLocaleEnabled"),
    ])?;
    assert::is_instance_of(&[
        value,
        &Value::from(r"Sylius\Component\Core\Model\ChannelInterface"),
    ])?;
    let default_locale = value.call("getDefaultLocale", &[])?;
    if !default_locale.is_null() && !value.call("hasLocale", &[&default_locale])?.is_truthy() {
        this.get("context")?
            .call("buildViolation", &[&constraint.get("message")?])?
            .call("atPath", &[&Value::from("defaultLocale")])?
            .call("addViolation", &[])?;
    }
    Ok(Value::Null)
}
