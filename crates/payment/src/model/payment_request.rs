//! `PaymentRequest`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Payment/Model/PaymentRequest.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Payment\Model\PaymentRequest";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[
            r"Sylius\Component\Payment\Model\PaymentRequestInterface",
            r"Sylius\Component\Payment\Encryption\EncryptionAwareInterface",
            r"Sylius\Resource\Model\ResourceInterface",
            r"Sylius\Resource\Model\TimestampableInterface",
        ])
        .uses(resource::model::timestampable::timestampable)
        .import(&[r"Symfony\Component\Uid\Uuid"])
        .property("protected ?Uuid $hash = null")
        .property("protected string $state = 'new'")
        .property("protected string $action = 'capture'")
        .property("protected mixed $payload = null")
        .property("protected array $responseData = []")
        .property("protected PaymentInterface $payment")
        .property("protected PaymentMethodInterface $method")
        .method(
            "__construct(PaymentInterface $payment, PaymentMethodInterface $method)",
            constructor,
        )
        .method("getId(): ?string", get_id)
        .getter("getHash(): ?Uuid", "hash")
        .getter("getPayment(): PaymentInterface", "payment")
        .getter("getState(): string", "state")
        .setter("setState(string $state): void", "state")
        .getter("getAction(): string", "action")
        .setter("setAction(string $action): void", "action")
        .getter("getPayload(): mixed", "payload")
        .setter("setPayload(mixed $payload): void", "payload")
        .getter("getResponseData(): array", "responseData")
        .setter("setResponseData(array $responseData): void", "responseData")
        .setter("setPayment(PaymentInterface $payment): void", "payment")
        .getter("getMethod(): PaymentMethodInterface", "method")
        .setter("setMethod(PaymentMethodInterface $method): void", "method")
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("payment", args[0].clone())?;
    this.set("method", args[1].clone())?;
    this.set("createdAt", construct("DateTime", &[])?)?;
    Ok(Value::Null)
}

/// `getId()`.
fn get_id(this: &Value, _: &[Value]) -> Outcome {
    Ok(match this.call("getHash", &[])? {
        Value::Null => Value::Null,
        object => object.call("__toString", &[])?,
    })
}
