//! `PaymentSecurityToken`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/PayumBundle/Model/PaymentSecurityToken.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\PayumBundle\Model\PaymentSecurityToken";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[
            r"Sylius\Bundle\PayumBundle\Model\PaymentSecurityTokenInterface",
            r"Payum\Core\Model\DetailsAggregateInterface",
            r"Payum\Core\Model\DetailsAwareInterface",
            r"Payum\Core\Security\TokenInterface",
            r"Sylius\Resource\Model\ResourceInterface",
        ])
        .property("protected $hash")
        .property("protected $details")
        .property("protected $afterUrl")
        .property("protected $targetUrl")
        .property("protected $gatewayName")
        .method("__construct()", constructor)
        .getter("getId(): string", "hash")
        .setter("setDetails($details): void", "details")
        .getter("getDetails()", "details")
        .getter("getHash(): string", "hash")
        .setter("setHash($hash): void", "hash")
        .getter("getTargetUrl(): string", "targetUrl")
        .setter("setTargetUrl($targetUrl): void", "targetUrl")
        .getter("getAfterUrl(): ?string", "afterUrl")
        .setter("setAfterUrl($afterUrl): void", "afterUrl")
        .getter("getGatewayName(): string", "gatewayName")
        .setter("setGatewayName($gatewayName): void", "gatewayName")
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, _: &[Value]) -> Outcome {
    this.set("hash", payum::random::generate_token()?)?;
    Ok(Value::Null)
}
