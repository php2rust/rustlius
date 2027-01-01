//! `AdminBasedLocaleContext`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/AdminBundle/Context/AdminBasedLocaleContext.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\AdminBundle\Context\AdminBasedLocaleContext";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Component\Locale\Context\LocaleContextInterface"])
        .import(&[
            r"Symfony\Component\Security\Core\Authentication\Token\Storage\TokenStorageInterface",
        ])
        .property("private TokenStorageInterface $tokenStorage")
        .method(
            "__construct(TokenStorageInterface $tokenStorage)",
            constructor,
        )
        .method("getLocaleCode(): string", get_locale_code)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("tokenStorage", args[0].clone())?;
    Ok(Value::Null)
}

/// `getLocaleCode()`.
fn get_locale_code(this: &Value, _: &[Value]) -> Outcome {
    let token = this.get("tokenStorage")?.call("getToken", &[])?;
    if token.is_null() {
        return Err(php::exception(
            r"Sylius\Component\Locale\Context\LocaleNotFoundException",
            &[],
        )?);
    }
    let user = token.call("getUser", &[])?;
    if !user.is_a(r"Sylius\Component\Core\Model\AdminUserInterface") {
        return Err(php::exception(
            r"Sylius\Component\Locale\Context\LocaleNotFoundException",
            &[],
        )?);
    }
    user.call("getLocaleCode", &[])
}
