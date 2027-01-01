//! `Token`.
//!
//! Upstream: payum/core/Payum/Core/Model/Token.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Payum\Core\Model\Token";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[
            r"Payum\Core\Security\TokenInterface",
            r"Payum\Core\Model\DetailsAwareInterface",
            r"Payum\Core\Model\DetailsAggregateInterface",
        ])
        .property("protected $details")
        .property("protected $hash")
        .property("protected $afterUrl")
        .property("protected $targetUrl")
        .property("protected $gatewayName")
        .method("__construct()", constructor)
        .getter("getDetails()", "details")
        .setter("setDetails($details)", "details")
        .getter("getHash()", "hash")
        .setter("setHash($hash)", "hash")
        .getter("getTargetUrl()", "targetUrl")
        .setter("setTargetUrl($targetUrl)", "targetUrl")
        .getter("getAfterUrl()", "afterUrl")
        .setter("setAfterUrl($afterUrl)", "afterUrl")
        .getter("getGatewayName()", "gatewayName")
        .setter("setGatewayName($gatewayName)", "gatewayName")
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, _: &[Value]) -> Outcome {
    this.set("hash", crate::random::generate_token()?)?;
    Ok(Value::Null)
}
