//! `ExpiredCartsRemover`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/OrderBundle/Remover/ExpiredCartsRemover.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\OrderBundle\Remover\ExpiredCartsRemover";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Component\Order\Remover\ExpiredCartsRemoverInterface"])
        .import(&[
            r"Doctrine\Persistence\ObjectManager",
            r"Sylius\Component\Order\Repository\OrderRepositoryInterface",
            r"Symfony\Component\EventDispatcher\EventDispatcherInterface",
        ])
        .property("private OrderRepositoryInterface $orderRepository")
        .property("private ObjectManager $orderManager")
        .property("private EventDispatcherInterface $eventDispatcher")
        .property("private string $expirationPeriod")
        .property("private int $batchSize")
        .method(
            "__construct(\
                 OrderRepositoryInterface $orderRepository, ObjectManager $orderManager, \
                 EventDispatcherInterface $eventDispatcher, string $expirationPeriod, int \
                 $batchSize = 100)",
            constructor,
        )
        .method("remove(): void", remove)
        .method("private getBatch(): array", get_batch)
        .method(
            "private processDeletion(array $deletedCarts): void",
            process_deletion,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("orderRepository", args[0].clone())?;
    this.set("orderManager", args[1].clone())?;
    this.set("eventDispatcher", args[2].clone())?;
    this.set("expirationPeriod", args[3].clone())?;
    this.set("batchSize", args[4].clone())?;
    Ok(Value::Null)
}

/// `remove()`.
fn remove(this: &Value, _: &[Value]) -> Outcome {
    let mut expired_carts;
    while !same(&Value::from(PhpArray::new()), &{
        expired_carts = this.call("getBatch", &[])?;
        expired_carts.clone()
    }) {
        for (_, expired_cart) in expired_carts.pairs()? {
            this.get("orderManager")?.call("remove", &[&expired_cart])?;
        }
        this.call("processDeletion", &[&expired_carts])?;
    }
    Ok(Value::Null)
}

/// `getBatch()`.
fn get_batch(this: &Value, _: &[Value]) -> Outcome {
    let terminal_date = construct(
        "DateTime",
        &[&php::sprintf(&[
            &Value::from("-%s"),
            &this.get("expirationPeriod")?,
        ])?],
    )?;
    this.get("orderRepository")?.call(
        "findCartsNotModifiedSince",
        &[&terminal_date, &this.get("batchSize")?],
    )
}

/// `processDeletion()`.
fn process_deletion(this: &Value, args: &[Value]) -> Outcome {
    let deleted_carts = &args[0];
    this.get("eventDispatcher")?.call(
        "dispatch",
        &[
            &construct(
                r"Symfony\Component\EventDispatcher\GenericEvent",
                &[deleted_carts],
            )?,
            &Value::from("sylius.carts.pre_remove"),
        ],
    )?;
    this.get("orderManager")?.call("flush", &[])?;
    this.get("eventDispatcher")?.call(
        "dispatch",
        &[
            &construct(
                r"Symfony\Component\EventDispatcher\GenericEvent",
                &[deleted_carts],
            )?,
            &Value::from("sylius.carts.post_remove"),
        ],
    )?;
    this.get("orderManager")?.call("clear", &[])?;
    Ok(Value::Null)
}
