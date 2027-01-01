//! `AuthenticationSuccessHandler`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/UserBundle/Authentication/AuthenticationSuccessHandler.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\UserBundle\Authentication\AuthenticationSuccessHandler";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(
            r"Symfony\Component\Security\Http\Authentication\DefaultAuthenticationSuccessHandler",
        )
        .import(&[
            r"Symfony\Component\HttpFoundation\Request",
            r"Symfony\Component\HttpFoundation\Response",
            r"Symfony\Component\Security\Core\Authentication\Token\TokenInterface",
        ])
        .method(
            "onAuthenticationSuccess(Request $request, TokenInterface $token): Response",
            on_authentication_success,
        )
        .register();
}

/// `onAuthenticationSuccess()`.
fn on_authentication_success(this: &Value, args: &[Value]) -> Outcome {
    let request = &args[0];
    let token = &args[1];
    if request.call("isXmlHttpRequest", &[])?.is_truthy() {
        let user = token.call("getUser", &[])?;
        assert::not_null(&[&user])?;
        assert::method_exists(&[&user, &Value::from("getUsername")])?;
        return construct(
            r"Symfony\Component\HttpFoundation\JsonResponse",
            &[&Value::from(
                php_array!["success" => true, "username" => user.call("getUsername", &[])?],
            )],
        );
    }
    this.call_of(
        r"Symfony\Component\Security\Http\Authentication\DefaultAuthenticationSuccessHandler",
        "onAuthenticationSuccess",
        &[request, token],
    )
}
