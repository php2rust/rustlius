//! `OrderCustomerIpListener`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ShopBundle/EventListener/OrderCustomerIpListener.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\ShopBundle\EventListener\OrderCustomerIpListener";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .import(&[
            r"Sylius\Bundle\CoreBundle\Assigner\IpAssignerInterface",
            r"Sylius\Component\Core\Model\OrderInterface",
            r"Symfony\Component\HttpFoundation\RequestStack",
            r"Symfony\Component\Workflow\Event\Event",
        ])
        .property("private readonly IpAssignerInterface $ipAssigner")
        .property("private readonly RequestStack $requestStack")
        .method(
            "__construct(IpAssignerInterface $ipAssigner, RequestStack $requestStack)",
            constructor,
        )
        .method("__invoke(Event|OrderInterface $event): void", invoke)
        .method(
            "private getOrder(Event|OrderInterface $event): OrderInterface",
            get_order,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("ipAssigner", args[0].clone())?;
    this.set("requestStack", args[1].clone())?;
    Ok(Value::Null)
}

/// `__invoke()`.
fn invoke(this: &Value, args: &[Value]) -> Outcome {
    let event = &args[0];
    let order = this.call("getOrder", &[event])?;
    let request = this.get("requestStack")?.call("getMainRequest", &[])?;
    if request.is_null() {
        return Ok(Value::Null);
    }
    this.get("ipAssigner")?
        .call("assign", &[&order, &request])?;
    Ok(Value::Null)
}

/// `getOrder()`.
fn get_order(_: &Value, args: &[Value]) -> Outcome {
    let event = &args[0];
    let mut order = Value::Null;
    if event.is_a(r"Symfony\Component\Workflow\Event\Event") {
        order = event.call("getSubject", &[])?;
        assert::is_instance_of(&[
            &order,
            &Value::from(r"Sylius\Component\Core\Model\OrderInterface"),
        ])?;
    }
    if event.is_a(r"Sylius\Component\Core\Model\OrderInterface") {
        order = event.clone();
    }
    Ok(order)
}
