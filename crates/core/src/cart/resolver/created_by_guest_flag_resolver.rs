//! `CreatedByGuestFlagResolver`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Core/Cart/Resolver/CreatedByGuestFlagResolver.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Core\Cart\Resolver\CreatedByGuestFlagResolver";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Component\Core\Cart\Resolver\CreatedByGuestFlagResolverInterface"])
        .import(&[
            r"Symfony\Component\Security\Core\Authentication\Token\Storage\TokenStorageInterface",
        ])
        .property("private TokenStorageInterface $tokenStorage")
        .setter(
            "__construct(TokenStorageInterface $tokenStorage)",
            "tokenStorage",
        )
        .method("resolveFlag(): bool", resolve_flag)
        .register();
}

/// `resolveFlag()`.
fn resolve_flag(this: &Value, _: &[Value]) -> Outcome {
    let token = this.get("tokenStorage")?.call("getToken", &[])?;
    if token.is_null() {
        return Ok(Value::from(true));
    }
    let user = token.call("getUser", &[])?;
    Ok(Value::from(user.is_null()))
}
