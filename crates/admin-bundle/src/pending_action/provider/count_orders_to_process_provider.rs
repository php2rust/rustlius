//! `CountOrdersToProcessProvider`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/AdminBundle/PendingAction/Provider/CountOrdersToProcessProvider.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str =
    r"Sylius\Bundle\AdminBundle\PendingAction\Provider\CountOrdersToProcessProvider";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[
            r"Sylius\Bundle\AdminBundle\PendingAction\Provider\PendingActionCountProviderInterface",
        ])
        .import(&[
            r"Sylius\Component\Core\Model\ChannelInterface",
            r"Sylius\Component\Core\Repository\OrderRepositoryInterface",
        ])
        .property("private OrderRepositoryInterface $orderRepository")
        .method(
            "__construct(OrderRepositoryInterface $orderRepository)",
            constructor,
        )
        .method("count(?ChannelInterface $channel = null): int", count)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("orderRepository", args[0].clone())?;
    Ok(Value::Null)
}

/// `count()`.
fn count(this: &Value, args: &[Value]) -> Outcome {
    let channel = &args[0];
    assert::not_null(&[channel])?;
    this.get("orderRepository")?
        .call("countNewByChannel", &[channel])
}
