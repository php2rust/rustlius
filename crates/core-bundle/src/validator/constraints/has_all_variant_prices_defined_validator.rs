//! `HasAllVariantPricesDefinedValidator`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/Validator/Constraints/HasAllVariantPricesDefinedValidator.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str =
    r"Sylius\Bundle\CoreBundle\Validator\Constraints\HasAllVariantPricesDefinedValidator";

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
        value,
        &Value::from(r"Sylius\Component\Core\Model\ProductInterface"),
    ])?;
    assert::is_instance_of(&[
        constraint,
        &Value::from(r"Sylius\Bundle\CoreBundle\Validator\Constraints\HasAllVariantPricesDefined"),
    ])?;
    if value.call("isSimple", &[])?.is_truthy() {
        return Ok(Value::Null);
    }
    let channels = value.call("getChannels", &[])?;
    for (_, product_variant) in value.call("getVariants", &[])?.pairs()? {
        for (_, channel) in channels.pairs()? {
            let channel_pricing =
                product_variant.call("getChannelPricingForChannel", &[&channel])?;
            if channel_pricing.is_null() || channel_pricing.call("getPrice", &[])?.is_null() {
                this.get("context")?
                    .call("buildViolation", &[&constraint.get("message")?])?
                    .call("atPath", &[&Value::from("channels")])?
                    .call("addViolation", &[])?;
                return Ok(Value::Null);
            }
        }
    }
    Ok(Value::Null)
}
