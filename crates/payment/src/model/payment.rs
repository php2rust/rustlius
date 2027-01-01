//! `Payment`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Payment/Model/Payment.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Payment\Model\Payment";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[
            r"Sylius\Component\Payment\Model\PaymentInterface",
            r"Sylius\Resource\Model\ResourceInterface",
            r"Sylius\Resource\Model\TimestampableInterface",
        ])
        .uses(resource::model::timestampable::timestampable)
        .import(&[r"Doctrine\Common\Collections\Collection"])
        .property("protected $id")
        .property("protected $method")
        .property("protected $currencyCode")
        .property("protected $amount = 0")
        .property("protected $state = 'cart'")
        .property("protected $details = []")
        .property("protected Collection $paymentRequests")
        .method("__construct()", constructor)
        .getter("getId()", "id")
        .getter("getMethod(): ?PaymentMethodInterface", "method")
        .setter("setMethod(?PaymentMethodInterface $method): void", "method")
        .getter("getCurrencyCode(): ?string", "currencyCode")
        .setter(
            "setCurrencyCode(string $currencyCode): void",
            "currencyCode",
        )
        .getter("getAmount(): ?int", "amount")
        .setter("setAmount(int $amount): void", "amount")
        .getter("getState(): ?string", "state")
        .setter("setState(string $state): void", "state")
        .getter("getDetails(): array", "details")
        .setter("setDetails(array $details): void", "details")
        .getter("getPaymentRequests(): Collection", "paymentRequests")
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, _: &[Value]) -> Outcome {
    this.set("createdAt", construct("DateTime", &[])?)?;
    this.set("paymentRequests", collection::empty())?;
    Ok(Value::Null)
}
