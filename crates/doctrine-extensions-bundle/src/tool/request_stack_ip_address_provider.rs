//! `RequestStackIpAddressProvider`.
//!
//! Upstream: stof/doctrine-extensions-bundle/src/Tool/RequestStackIpAddressProvider.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Stof\DoctrineExtensionsBundle\Tool\RequestStackIpAddressProvider";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Gedmo\Tool\IpAddressProviderInterface"])
        .import(&[r"Symfony\Component\HttpFoundation\RequestStack"])
        .property("private ?RequestStack $requestStack")
        .setter("__construct(?RequestStack $requestStack)", "requestStack")
        .method("getAddress(): ?string", get_address)
        .register();
}

/// `getAddress()`.
fn get_address(this: &Value, _: &[Value]) -> Outcome {
    if this.get("requestStack")?.is_null() {
        return Ok(Value::Null);
    }
    let request = this.get("requestStack")?.call("getCurrentRequest", &[])?;
    if request.is_null() {
        return Ok(Value::Null);
    }
    request.call("getClientIp", &[])
}
