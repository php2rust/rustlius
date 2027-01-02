//! `ReplyToSymfonyResponseConverter`.
//!
//! Upstream: payum/core/Payum/Core/Bridge/Symfony/ReplyToSymfonyResponseConverter.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Payum\Core\Bridge\Symfony\ReplyToSymfonyResponseConverter";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .import(&[r"Payum\Core\Reply\ReplyInterface"])
        .method("convert(ReplyInterface $reply)", convert)
        .register();
}

/// `convert()`.
fn convert(_: &Value, args: &[Value]) -> Outcome {
    let reply = &args[0];
    if reply.is_a(r"Payum\Core\Bridge\Symfony\Reply\HttpResponse") {
        return reply.call("getResponse", &[]);
    } else if reply.is_a(r"Payum\Core\Reply\HttpResponse") {
        let mut headers = reply.call("getHeaders", &[])?;
        php::assign(
            &mut headers,
            &[Some("X-Status-Code".into())],
            reply.call("getStatusCode", &[])?,
        )?;
        return construct(
            r"Symfony\Component\HttpFoundation\Response",
            &[
                &reply.call("getContent", &[])?,
                &reply.call("getStatusCode", &[])?,
                &headers,
            ],
        );
    }
    let ro = construct("ReflectionObject", &[reply])?;
    Err(php::exception(
        r"Payum\Core\Exception\LogicException",
        &[
            &php::sprintf(&[
                &Value::from("Cannot convert reply %s to http response."),
                &ro.call("getShortName", &[])?,
            ])?,
            &Value::from(0),
            reply,
        ],
    )?)
}
