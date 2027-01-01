//! `AuthenticationFailureHandler`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/UserBundle/Authentication/AuthenticationFailureHandler.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\UserBundle\Authentication\AuthenticationFailureHandler";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(
            r"Symfony\Component\Security\Http\Authentication\DefaultAuthenticationFailureHandler",
        )
        .import(&[
            r"Psr\Log\LoggerInterface",
            r"Symfony\Component\HttpFoundation\Request",
            r"Symfony\Component\HttpFoundation\Response",
            r"Symfony\Component\HttpKernel\HttpKernelInterface",
            r"Symfony\Component\Security\Core\Exception\AuthenticationException",
            r"Symfony\Component\Security\Http\HttpUtils",
            r"Symfony\Contracts\Translation\TranslatorInterface",
        ])
        .property("private readonly ?TranslatorInterface $translator")
        .method(
            "__construct(\
                 HttpKernelInterface $httpKernel, HttpUtils $httpUtils, array $options = [], \
                 ?LoggerInterface $logger = null, ?TranslatorInterface $translator = null)",
            constructor,
        )
        .method(
            "onAuthenticationFailure(\
                 Request $request, AuthenticationException $exception): Response",
            on_authentication_failure,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("translator", args[4].clone())?;
    let http_kernel = &args[0];
    let http_utils = &args[1];
    let options = &args[2];
    let logger = &args[3];
    this.call_of(
        r"Symfony\Component\Security\Http\Authentication\DefaultAuthenticationFailureHandler",
        "__construct",
        &[http_kernel, http_utils, options, logger],
    )?;
    Ok(Value::Null)
}

/// `onAuthenticationFailure()`.
fn on_authentication_failure(this: &Value, args: &[Value]) -> Outcome {
    let request = &args[0];
    let exception = &args[1];
    if request.call("isXmlHttpRequest", &[])?.is_truthy() {
        return construct(
            r"Symfony\Component\HttpFoundation\JsonResponse",
            &[
                &Value::from(
                    php_array!["success" => false, "message" => match match this.get("translator")? { Value::Null => Value::Null, object => object.call("trans", &[&exception.call("getMessageKey", &[])?, &Value::from(PhpArray::new()), &Value::from("security"), &request.call("getLocale", &[])?])? } { Value::Null => exception.call("getMessageKey", &[])?, value => value }],
                ),
                &Value::from(401),
            ],
        );
    }
    this.call_of(
        r"Symfony\Component\Security\Http\Authentication\DefaultAuthenticationFailureHandler",
        "onAuthenticationFailure",
        &[request, exception],
    )
}
