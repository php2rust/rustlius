//! `ShopUserVoter`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ApiBundle/Security/ShopUserVoter.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\ApiBundle\Security\ShopUserVoter";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Symfony\Component\Security\Core\Authorization\Voter\Voter")
        .import(&[r"Symfony\Component\Security\Core\Authentication\Token\TokenInterface"])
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

/// `supports()`.
fn supports(_: &Value, args: &[Value]) -> Outcome {
    let attribute = &args[0];
    if same(&Value::from("SYLIUS_SHOP_USER"), attribute) {
        return Ok(Value::from(true));
    }
    Ok(Value::from(false))
}

/// `supportsAttribute()`.
fn supports_attribute(_: &Value, args: &[Value]) -> Outcome {
    let attribute = &args[0];
    Ok(Value::from(same(
        &Value::from("SYLIUS_SHOP_USER"),
        attribute,
    )))
}

/// `voteOnAttribute()`.
fn vote_on_attribute(_: &Value, args: &[Value]) -> Outcome {
    let token = &args[2];
    let user = token.call("getUser", &[])?;
    if !user.is_a(r"Sylius\Component\Core\Model\ShopUserInterface") {
        return Ok(Value::from(false));
    }
    php::in_array(&[
        &Value::from("ROLE_USER"),
        &user.call("getRoles", &[])?,
        &Value::from(true),
    ])
}
