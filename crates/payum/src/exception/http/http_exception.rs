//! `HttpException`.
//!
//! Upstream: payum/core/Payum/Core/Exception/Http/HttpException.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Payum\Core\Exception\Http\HttpException";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Payum\Core\Exception\RuntimeException")
        .implements(&[r"Payum\Core\Exception\Http\HttpExceptionInterface"])
        .import(&[
            r"Psr\Http\Message\RequestInterface",
            r"Psr\Http\Message\ResponseInterface",
        ])
        .property("protected $request")
        .property("protected $response")
        .setter("setRequest(RequestInterface $request)", "request")
        .getter("getRequest()", "request")
        .setter("setResponse(ResponseInterface $response)", "response")
        .getter("getResponse()", "response")
        .method(
            "static factory(RequestInterface $request, ResponseInterface $response)",
            factory,
        )
        .register();
}

/// `factory()`.
fn factory(_: &Value, args: &[Value]) -> Outcome {
    let request = &args[0];
    let response = &args[1];
    let mut label = Value::Null;
    if !ops::less(&response.call("getStatusCode", &[])?, &Value::from(400))
        && ops::less(&response.call("getStatusCode", &[])?, &Value::from(500))
    {
        label = "Client error response".into();
    } else if !ops::less(&response.call("getStatusCode", &[])?, &Value::from(500))
        && ops::less(&response.call("getStatusCode", &[])?, &Value::from(600))
    {
        label = "Server error response".into();
    } else {
        label = "Unsuccessful response".into();
    }
    let message = php::implode(&[
        &Value::from("\n"),
        &Value::from(php_array![
            label.clone(),
            php::concat(&[
                &Value::from("[status code] "),
                &response.call("getStatusCode", &[])?
            ])?,
            php::concat(&[
                &Value::from("[reason phrase] "),
                &response.call("getReasonPhrase", &[])?
            ])?,
            php::concat(&[&Value::from("[url] "), &request.call("getUri", &[])?])?
        ]),
    ])?;
    let e = construct(CLASS, &[&message, &response.call("getStatusCode", &[])?])?;
    e.call("setResponse", &[response])?;
    e.call("setRequest", &[request])?;
    Ok(e)
}
