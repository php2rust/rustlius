//! `AuthorizeFactory`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/PayumBundle/Factory/AuthorizeFactory.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\PayumBundle\Factory\AuthorizeFactory";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Bundle\PayumBundle\Factory\TokenAggregateRequestFactoryInterface"])
        .import(&[
            r"Payum\Core\Security\TokenAggregateInterface",
            r"Payum\Core\Security\TokenInterface",
        ])
        .method(
            "createNewWithToken(TokenInterface $token): TokenAggregateInterface",
            create_new_with_token,
        )
        .register();
}

/// `createNewWithToken()`.
fn create_new_with_token(_: &Value, args: &[Value]) -> Outcome {
    let token = &args[0];
    construct(r"Payum\Core\Request\Authorize", &[token])
}
