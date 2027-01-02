//! `HttpRequestVerifier`.
//!
//! Upstream: payum/payum-bundle/Security/HttpRequestVerifier.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Payum\Bundle\PayumBundle\Security\HttpRequestVerifier";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Payum\Core\Security\HttpRequestVerifierInterface"])
        .import(&[
            r"Payum\Core\Security\TokenInterface",
            r"Payum\Core\Storage\StorageInterface",
        ])
        .property("protected StorageInterface $tokenStorage")
        .setter(
            "__construct(StorageInterface $tokenStorage)",
            "tokenStorage",
        )
        .method("verify($httpRequest)", verify)
        .method("invalidate(TokenInterface $token): void", invalidate)
        .register();
}

/// `verify()`.
fn verify(this: &Value, args: &[Value]) -> Outcome {
    let http_request = &args[0];
    let mut token = Value::Null;
    if !http_request.is_a(r"Symfony\Component\HttpFoundation\Request") {
        return Err(php::exception(
            r"Payum\Core\Exception\InvalidArgumentException",
            &[&php::sprintf(&[
                &Value::from("Invalid request given. Expected %s but it is %s"),
                &Value::from(r"Symfony\Component\HttpFoundation\Request"),
                &php::get_debug_type(&[http_request])?,
            ])?],
        )?);
    }
    let hash = match http_request
        .get("attributes")?
        .call("get", &[&Value::from("payum_token")])?
    {
        Value::Null => match http_request
            .get("query")?
            .call("get", &[&Value::from("payum_token")])?
        {
            Value::Null => http_request
                .get("request")?
                .call("get", &[&Value::from("payum_token")])?,
            value => value,
        },
        value => value,
    };
    if !hash.is_truthy() {
        return Err(php::exception(
            r"Symfony\Component\HttpKernel\Exception\NotFoundHttpException",
            &[&Value::from("Token parameter not set in request")],
        )?);
    }
    if hash.is_a(r"Payum\Core\Security\TokenInterface") {
        token = hash.clone();
    } else {
        token = this.get("tokenStorage")?.call("find", &[&hash])?;
        if !token.is_truthy() {
            return Err(php::exception(
                r"Symfony\Component\HttpKernel\Exception\NotFoundHttpException",
                &[&php::sprintf(&[
                    &Value::from("A token with hash `%s` could not be found."),
                    &hash,
                ])?],
            )?);
        }
        if !call_static(
            r"Payum\Core\Security\Util\RequestTokenVerifier",
            "isValid",
            &[
                &http_request.call("getUri", &[])?,
                &token.call("getTargetUrl", &[])?,
            ],
        )?
        .is_truthy()
        {
            return Err(php::exception(
                r"Symfony\Component\HttpKernel\Exception\HttpException",
                &[
                    &Value::from(400),
                    &php::sprintf(&[
                        &Value::from(
                            "The current url %s not match target url %s set in the token.",
                        ),
                        &http_request.call("getUri", &[])?,
                        &token.call("getTargetUrl", &[])?,
                    ])?,
                ],
            )?);
        }
    }
    Ok(token)
}

/// `invalidate()`.
fn invalidate(this: &Value, args: &[Value]) -> Outcome {
    let token = &args[0];
    this.get("tokenStorage")?.call("delete", &[token])?;
    Ok(Value::Null)
}
