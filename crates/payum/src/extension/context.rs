//! `Context`.
//!
//! Upstream: payum/core/Payum/Core/Extension/Context.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Payum\Core\Extension\Context";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .import(&[
            "Exception",
            r"Payum\Core\Action\ActionInterface",
            r"Payum\Core\GatewayInterface",
            r"Payum\Core\Reply\ReplyInterface",
        ])
        .property("protected $gateway")
        .property("protected $request")
        .property("protected $action")
        .property("protected $reply")
        .property("protected $exception")
        .property("protected $previous")
        .method(
            "__construct(GatewayInterface $gateway, $request, array $previous)",
            constructor,
        )
        .getter("getAction()", "action")
        .setter("setAction(ActionInterface $action)", "action")
        .getter("getReply()", "reply")
        .setter("setReply(?ReplyInterface $reply = null)", "reply")
        .getter("getException()", "exception")
        .setter("setException(?Exception $exception = null)", "exception")
        .getter("getGateway()", "gateway")
        .getter("getPrevious()", "previous")
        .getter("getRequest()", "request")
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    let gateway = &args[0];
    let request = &args[1];
    let previous = &args[2];
    this.set("gateway", gateway.clone())?;
    this.set("request", request.clone())?;
    this.set("previous", previous.clone())?;
    Ok(Value::Null)
}
