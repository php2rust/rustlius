//! `HttpResponse`.
//!
//! Upstream: payum/core/Payum/Core/Bridge/Symfony/Reply/HttpResponse.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Payum\Core\Bridge\Symfony\Reply\HttpResponse";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Payum\Core\Reply\Base")
        .import(&[r"Symfony\Component\HttpFoundation\Response"])
        .property("protected $response")
        .setter("__construct(Response $response)", "response")
        .getter("getResponse()", "response")
        .register();
}
