//! `CustomerContext`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/Context/CustomerContext.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\CoreBundle\Context\CustomerContext";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Component\Customer\Context\CustomerContextInterface"])
        .import(&[
            r"Sylius\Component\Customer\Model\CustomerInterface",
            r"Symfony\Component\Security\Core\Authentication\Token\Storage\TokenStorageInterface",
            r"Symfony\Component\Security\Core\Authorization\AuthorizationCheckerInterface",
        ])
        .property("private TokenStorageInterface $tokenStorage")
        .property("private AuthorizationCheckerInterface $authorizationChecker")
        .method(
            "__construct(\
                 TokenStorageInterface $tokenStorage, AuthorizationCheckerInterface \
                 $authorizationChecker)",
            constructor,
        )
        .method("getCustomer(): ?CustomerInterface", get_customer)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("tokenStorage", args[0].clone())?;
    this.set("authorizationChecker", args[1].clone())?;
    Ok(Value::Null)
}

/// `getCustomer()`.
fn get_customer(this: &Value, _: &[Value]) -> Outcome {
    let token = this.get("tokenStorage")?.call("getToken", &[])?;
    if token.is_null() {
        return Ok(Value::Null);
    }
    let user = token.call("getUser", &[])?;
    if user.is_a(r"Sylius\Component\Core\Model\ShopUserInterface")
        && this
            .get("authorizationChecker")?
            .call("isGranted", &[&Value::from("IS_AUTHENTICATED_REMEMBERED")])?
            .is_truthy()
    {
        return user.call("getCustomer", &[]);
    }
    Ok(Value::Null)
}
