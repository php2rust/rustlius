//! `ReplyToSymfonyResponseConverter`.
//!
//! Upstream: payum/payum-bundle/ReplyToSymfonyResponseConverter.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Payum\Bundle\PayumBundle\ReplyToSymfonyResponseConverter";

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
    if reply.is_a(r"Payum\Bundle\PayumBundle\Reply\HttpResponse")
        || reply.is_a(r"Payum\Core\Bridge\Symfony\Reply\HttpResponse")
    {
        return reply.call("getResponse", &[]);
    }
    if reply.is_a(r"Payum\Core\Reply\HttpResponse") {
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
    let class = reply
        .as_object()
        .map(|reply| reply.class().to_owned())
        .unwrap_or_default();
    let short_name = class.rsplit('\\').next().unwrap_or_default();
    Err(php::exception(
        r"Payum\Core\Exception\LogicException",
        &[
            &php::sprintf(&[
                &Value::from("Cannot convert reply %s to http response."),
                &Value::from(short_name),
            ])?,
            &Value::from(0),
            reply,
        ],
    )?)
}
