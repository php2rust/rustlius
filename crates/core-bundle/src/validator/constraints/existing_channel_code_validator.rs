//! `ExistingChannelCodeValidator`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/Validator/Constraints/ExistingChannelCodeValidator.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str =
    r"Sylius\Bundle\CoreBundle\Validator\Constraints\ExistingChannelCodeValidator";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Symfony\Component\Validator\ConstraintValidator")
        .import(&[
            r"Sylius\Component\Channel\Repository\ChannelRepositoryInterface",
            r"Symfony\Component\Validator\Constraint",
        ])
        .property("private ChannelRepositoryInterface $channelRepository")
        .method(
            "__construct(ChannelRepositoryInterface $channelRepository)",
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
    this.set("channelRepository", args[0].clone())?;
    Ok(Value::Null)
}

/// `validate()`.
fn validate(this: &Value, args: &[Value]) -> Outcome {
    let value = &args[0];
    let constraint = &args[1];
    assert::null_or_string(&[value])?;
    assert::is_instance_of(&[
        constraint,
        &Value::from(r"Sylius\Bundle\CoreBundle\Validator\Constraints\ExistingChannelCode"),
    ])?;
    if value.is_null() || same(value, &Value::from("")) {
        return Ok(Value::Null);
    }
    if this
        .get("channelRepository")?
        .call("findOneByCode", &[value])?
        .is_null()
    {
        this.get("context")?
            .call("buildViolation", &[&constraint.get("message")?])?
            .call("setParameter", &[&Value::from("{{ channelCode }}"), value])?
            .call("addViolation", &[])?;
    }
    Ok(Value::Null)
}
