//! `NewCustomersComponent`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/AdminBundle/Twig/Component/Dashboard/NewCustomersComponent.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\AdminBundle\Twig\Component\Dashboard\NewCustomersComponent";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .uses(twig_hooks_bundle::twig::component::hookable_component::hookable_component)
        .import(&[r"Sylius\Component\Core\Repository\CustomerRepositoryInterface"])
        .property("int $limit = 5")
        .property("protected readonly CustomerRepositoryInterface $customerRepository")
        .method(
            "__construct(CustomerRepositoryInterface $customerRepository)",
            constructor,
        )
        .method("getNewCustomers(): array", get_new_customers)
        .attribute(
            "getNewCustomers",
            "ExposeInTemplate",
            &[("name", "new_customers".into())],
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("customerRepository", args[0].clone())?;
    Ok(Value::Null)
}

/// `getNewCustomers()`.
fn get_new_customers(this: &Value, _: &[Value]) -> Outcome {
    this.get("customerRepository")?
        .call("findLatest", &[&this.get("limit")?])
}
