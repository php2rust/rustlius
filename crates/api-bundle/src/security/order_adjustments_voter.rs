//! `OrderAdjustmentsVoter`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ApiBundle/Security/OrderAdjustmentsVoter.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\ApiBundle\Security\OrderAdjustmentsVoter";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Symfony\Component\Security\Core\Authorization\Voter\Voter")
        .import(&[
            r"Sylius\Bundle\ApiBundle\Provider\AdjustmentOrderProviderInterface",
            r"Symfony\Component\Security\Core\Authentication\Token\TokenInterface",
        ])
        .property("private AdjustmentOrderProviderInterface $adjustmentOrderProvider")
        .method(
            "__construct(AdjustmentOrderProviderInterface $adjustmentOrderProvider)",
            constructor,
        )
        .method(
            "protected supports(string $attribute, mixed $subject): bool",
            supports,
        )
        .method(
            "supportsAttribute(string $attribute): bool",
            supports_attribute,
        )
        .method(
            "protected voteOnAttribute(\
                 string $attribute, mixed $subject, TokenInterface $token, mixed $vote = null): \
                 bool",
            vote_on_attribute,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("adjustmentOrderProvider", args[0].clone())?;
    Ok(Value::Null)
}

/// `supports()`.
fn supports(_: &Value, args: &[Value]) -> Outcome {
    let subject = &args[1];
    Ok(Value::from(
        subject.is_a(r"Doctrine\Common\Collections\Collection")
            || php::is_array(&[subject])?.is_truthy(),
    ))
}

/// `supportsAttribute()`.
fn supports_attribute(_: &Value, args: &[Value]) -> Outcome {
    let attribute = &args[0];
    Ok(Value::from(same(
        &Value::from("SYLIUS_ORDER_ADJUSTMENT"),
        attribute,
    )))
}

/// `voteOnAttribute()`.
fn vote_on_attribute(this: &Value, args: &[Value]) -> Outcome {
    let subject = &args[1];
    let token = &args[2];
    let user = token.call("getUser", &[])?;
    if same(subject, &Value::from(PhpArray::new()))
        || subject.call("isEmpty", &[])?.is_truthy()
        || !subject
            .call("first", &[])?
            .is_a(r"Sylius\Component\Core\Model\AdjustmentInterface")
    {
        return Ok(Value::from(true));
    }
    for (_, subject_item) in subject.pairs()? {
        if this
            .get("adjustmentOrderProvider")?
            .call("provide", &[&subject_item])?
            .is_truthy()
        {
            let order = this
                .get("adjustmentOrderProvider")?
                .call("provide", &[&subject_item])?;
            if !order.call("isCreatedByGuest", &[])?.is_truthy()
                || order.call("getUser", &[])?.is_truthy()
            {
                return Ok(Value::from(same(&order.call("getUser", &[])?, &user)));
            }
            break;
        }
    }
    Ok(Value::from(true))
}
