//! `HasAllPricesDefinedValidator`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/Validator/Constraints/HasAllPricesDefinedValidator.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str =
    r"Sylius\Bundle\CoreBundle\Validator\Constraints\HasAllPricesDefinedValidator";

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
        &Value::from(r"Sylius\Component\Core\Model\ProductVariantInterface"),
    ])?;
    assert::is_instance_of(&[
        constraint,
        &Value::from(r"Sylius\Bundle\CoreBundle\Validator\Constraints\HasAllPricesDefined"),
    ])?;
    let product = value.call("getProduct", &[])?;
    if product.is_null() {
        return Ok(Value::Null);
    }
    let channels = product.call("getChannels", &[])?;
    for (_, channel) in channels.pairs()? {
        let channel_pricing = value.call("getChannelPricingForChannel", &[&channel])?;
        if channel_pricing.is_null() || channel_pricing.call("getPrice", &[])?.is_null() {
            this.get("context")?
                .call("buildViolation", &[&constraint.get("message")?])?
                .call(
                    "atPath",
                    &[&php::sprintf(&[
                        &Value::from("channelPricings[%s].price"),
                        &channel.call("getCode", &[])?,
                    ])?],
                )?
                .call("addViolation", &[])?;
        }
    }
    Ok(Value::Null)
}
