//! `TokenBasedUserContext`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ApiBundle/Context/TokenBasedUserContext.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\ApiBundle\Context\TokenBasedUserContext";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Bundle\ApiBundle\Context\UserContextInterface"])
        .import(&[
            r"Symfony\Component\Security\Core\Authentication\Token\Storage\TokenStorageInterface",
            r"Symfony\Component\Security\Core\User\UserInterface",
        ])
        .property("private TokenStorageInterface $tokenStorage")
        .method(
            "__construct(TokenStorageInterface $tokenStorage)",
            constructor,
        )
        .method("getUser(): ?UserInterface", get_user)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("tokenStorage", args[0].clone())?;
    Ok(Value::Null)
}

/// `getUser()`.
fn get_user(this: &Value, _: &[Value]) -> Outcome {
    let user = match this.get("tokenStorage")?.call("getToken", &[])? {
        Value::Null => Value::Null,
        object => object.call("getUser", &[])?,
    };
    if !user.is_a(r"Symfony\Component\Security\Core\User\UserInterface") {
        return Ok(Value::Null);
    }
    Ok(user)
}
