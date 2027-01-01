//! `UnpaidOrdersStateUpdater`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Core/Updater/UnpaidOrdersStateUpdater.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Core\Updater\UnpaidOrdersStateUpdater";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Component\Core\Updater\UnpaidOrdersStateUpdaterInterface"])
        .import(&[
            r"Doctrine\Persistence\ObjectManager",
            r"Psr\Log\LoggerInterface",
            r"Sylius\Abstraction\StateMachine\StateMachineInterface",
            r"Sylius\Component\Core\Model\OrderInterface",
            r"Sylius\Component\Core\Repository\OrderRepositoryInterface",
        ])
        .property("private OrderRepositoryInterface $orderRepository")
        .property("private StateMachineInterface $stateMachine")
        .property("private string $expirationPeriod")
        .property("private LoggerInterface $logger")
        .property("private ObjectManager $orderManager")
        .property("private int $batchSize")
        .method(
            "__construct(\
                 OrderRepositoryInterface $orderRepository, StateMachineInterface \
                 $stateMachine, string $expirationPeriod, LoggerInterface $logger, \
                 ObjectManager $orderManager, int $batchSize = 100)",
            constructor,
        )
        .method("cancel(): void", cancel)
        .method(
            "private findExpiredUnpaidOrders(int $batchSize): array",
            find_expired_unpaid_orders,
        )
        .method(
            "private cancelOrder(OrderInterface $expiredUnpaidOrder): void",
            cancel_order,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("orderRepository", args[0].clone())?;
    this.set("stateMachine", args[1].clone())?;
    this.set("expirationPeriod", args[2].clone())?;
    this.set("logger", args[3].clone())?;
    this.set("orderManager", args[4].clone())?;
    this.set("batchSize", args[5].clone())?;
    Ok(Value::Null)
}

/// `cancel()`.
fn cancel(this: &Value, _: &[Value]) -> Outcome {
    let mut expired_unpaid_orders;
    while !same(&Value::from(PhpArray::new()), &{
        expired_unpaid_orders = this.call("findExpiredUnpaidOrders", &[&this.get("batchSize")?])?;
        expired_unpaid_orders.clone()
    }) {
        for (_, expired_unpaid_order) in expired_unpaid_orders.pairs()? {
            this.call("cancelOrder", &[&expired_unpaid_order])?;
        }
        this.get("orderManager")?.call("flush", &[])?;
        this.get("orderManager")?.call("clear", &[])?;
    }
    Ok(Value::Null)
}

/// `findExpiredUnpaidOrders()`.
fn find_expired_unpaid_orders(this: &Value, args: &[Value]) -> Outcome {
    let batch_size = &args[0];
    this.get("orderRepository")?.call(
        "findOrdersUnpaidSince",
        &[
            &construct(
                "DateTime",
                &[&php::concat(&[
                    &Value::from("-"),
                    &this.get("expirationPeriod")?,
                ])?],
            )?,
            batch_size,
        ],
    )
}

/// `cancelOrder()`.
fn cancel_order(this: &Value, args: &[Value]) -> Outcome {
    let expired_unpaid_order = &args[0];
    match php::attempt(|| {
        this.get("stateMachine")?.call(
            "apply",
            &[
                expired_unpaid_order,
                &Value::from("sylius_order"),
                &Value::from("cancel"),
            ],
        )?;
        Ok(())
    }) {
        Ok(()) => {}
        Err(thrown)
            if php::is_thrown(
                &thrown,
                &[r"Sylius\Abstraction\StateMachine\Exception\StateMachineExecutionException"],
            ) =>
        {
            let e = php::caught(thrown);
            this.get("logger")?.call("error", &[&php::sprintf(&[&Value::from("An error occurred while cancelling unpaid order #%s"), &expired_unpaid_order.call("getId", &[])?])?, &Value::from(php_array!["exception" => e.clone(), "message" => e.call("getMessage", &[])?])])?;
        }
        Err(thrown) => return Err(thrown),
    }
    Ok(Value::Null)
}
