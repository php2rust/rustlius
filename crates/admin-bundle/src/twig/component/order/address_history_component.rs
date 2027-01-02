//! `AddressHistoryComponent`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/AdminBundle/Twig/Component/Order/AddressHistoryComponent.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\AdminBundle\Twig\Component\Order\AddressHistoryComponent";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .uses(twig_hooks_bundle::twig::component::hookable_component::hookable_component)
        .import(&[r"Sylius\Resource\Doctrine\Persistence\RepositoryInterface"])
        .property("?string $addressId = null")
        .property("?string $header = null")
        .property("?string $sort = 'desc'")
        .property("protected readonly RepositoryInterface $addressLogRepository")
        .method(
            "__construct(RepositoryInterface $addressLogRepository)",
            constructor,
        )
        .method("getAddressLogs(): array", get_address_logs)
        .attribute(
            "getAddressLogs",
            "ExposeInTemplate",
            &[("name", "address_logs".into())],
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("addressLogRepository", args[0].clone())?;
    Ok(Value::Null)
}

/// `getAddressLogs()`.
fn get_address_logs(this: &Value, _: &[Value]) -> Outcome {
    this.get("addressLogRepository")?.call(
        "findBy",
        &[
            &Value::from(php_array!["objectId" => this.get("addressId")?]),
            &Value::from(php_array!["loggedAt" => this.get("sort")?]),
        ],
    )
}
