//! `GenericEvent`.
//!
//! Upstream: sylius/resource-bundle/src/Component/src/Symfony/EventDispatcher/GenericEvent.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Resource\Symfony\EventDispatcher\GenericEvent";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Symfony\Component\EventDispatcher\GenericEvent")
        .import(&[r"Symfony\Component\HttpFoundation\Response"])
        .property("private string $messageType = ''")
        .property("private string $message = ''")
        .property("private $messageParameters = []")
        .property("private int $errorCode = 500")
        .property("private ?Response $response = null")
        .method(
            "stop(\
                 string $message, string $type = 'error', array $parameters = [], int \
                 $errorCode = 500)",
            stop,
        )
        .method("isStopped(): bool", is_stopped)
        .getter("getMessageType(): string", "messageType")
        .setter("setMessageType($messageType): void", "messageType")
        .getter("getMessage(): string", "message")
        .setter("setMessage(string $message): void", "message")
        .getter("getMessageParameters(): array", "messageParameters")
        .setter(
            "setMessageParameters(array $messageParameters): void",
            "messageParameters",
        )
        .getter("getErrorCode(): int", "errorCode")
        .setter("setErrorCode(int $errorCode): void", "errorCode")
        .setter("setResponse(Response $response): void", "response")
        .method("hasResponse(): bool", has_response)
        .getter("getResponse(): ?Response", "response")
        .register();
}

/// `stop()`.
fn stop(this: &Value, args: &[Value]) -> Outcome {
    let message = &args[0];
    let type_ = &args[1];
    let parameters = &args[2];
    let error_code = &args[3];
    this.set("messageType", type_.clone())?;
    this.set("message", message.clone())?;
    this.set("messageParameters", parameters.clone())?;
    this.set("errorCode", error_code.clone())?;
    this.call("stopPropagation", &[])?;
    Ok(Value::Null)
}

/// `isStopped()`.
fn is_stopped(this: &Value, _: &[Value]) -> Outcome {
    this.call("isPropagationStopped", &[])
}

/// `hasResponse()`.
fn has_response(this: &Value, _: &[Value]) -> Outcome {
    Ok(Value::from(!this.get("response")?.is_null()))
}
