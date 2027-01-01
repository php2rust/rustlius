//! `CompleteOrderHandler`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ApiBundle/CommandHandler/Checkout/CompleteOrderHandler.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\ApiBundle\CommandHandler\Checkout\CompleteOrderHandler";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .import(&[
            r"Sylius\Abstraction\StateMachine\StateMachineInterface",
            r"Sylius\Bundle\ApiBundle\Command\Checkout\CompleteOrder",
            r"Sylius\Bundle\CoreBundle\Order\Checker\OrderPromotionsIntegrityCheckerInterface",
            r"Sylius\Component\Core\Model\OrderInterface",
            r"Sylius\Component\Core\Repository\OrderRepositoryInterface",
            r"Symfony\Component\Messenger\MessageBusInterface",
        ])
        .property("private OrderRepositoryInterface $orderRepository")
        .property("private StateMachineInterface $stateMachine")
        .property("private MessageBusInterface $commandBus")
        .property("private MessageBusInterface $eventBus")
        .property(
            "private OrderPromotionsIntegrityCheckerInterface $orderPromotionsIntegrityChecker",
        )
        .method(
            "__construct(\
                 OrderRepositoryInterface $orderRepository, StateMachineInterface \
                 $stateMachine, MessageBusInterface $commandBus, MessageBusInterface $eventBus, \
                 OrderPromotionsIntegrityCheckerInterface $orderPromotionsIntegrityChecker)",
            constructor,
        )
        .method(
            "__invoke(CompleteOrder $completeOrder): OrderInterface",
            invoke,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("orderRepository", args[0].clone())?;
    this.set("stateMachine", args[1].clone())?;
    this.set("commandBus", args[2].clone())?;
    this.set("eventBus", args[3].clone())?;
    this.set("orderPromotionsIntegrityChecker", args[4].clone())?;
    Ok(Value::Null)
}

/// `__invoke()`.
fn invoke(this: &Value, args: &[Value]) -> Outcome {
    let complete_order = &args[0];
    let order_token_value = complete_order.get("orderTokenValue")?;
    let cart = this.get("orderRepository")?.call(
        "findOneBy",
        &[&Value::from(
            php_array!["tokenValue" => order_token_value.clone()],
        )],
    )?;
    assert::not_null(&[
        &cart,
        &php::sprintf(&[
            &Value::from("Order with %s token has not been found."),
            &order_token_value,
        ])?,
    ])?;
    assert::not_null(&[
        &cart.call("getCustomer", &[])?,
        &Value::from("Please enter your email before completing the order."),
    ])?;
    if !complete_order.get("notes")?.is_null() {
        cart.call("setNotes", &[&complete_order.get("notes")?])?;
    }
    let old_total = cart.call("getTotal", &[])?;
    let promotion = this
        .get("orderPromotionsIntegrityChecker")?
        .call("check", &[&cart])?;
    if promotion.is_truthy() {
        this.get("commandBus")?.call(
            "dispatch",
            &[
                &construct(
                    r"Sylius\Bundle\ApiBundle\Command\Cart\InformAboutCartRecalculation",
                    &[&promotion.call("getName", &[])?],
                )?,
                &Value::from(php_array![construct(
                    r"Symfony\Component\Messenger\Stamp\DispatchAfterCurrentBusStamp",
                    &[]
                )?]),
            ],
        )?;
        return Ok(cart);
    }
    if !same(&old_total, &cart.call("getTotal", &[])?) {
        return Err(php::exception(
            r"Sylius\Bundle\ApiBundle\CommandHandler\Checkout\Exception\OrderTotalHasChangedException",
            &[],
        )?);
    }
    assert::is_true(&[
        &this.get("stateMachine")?.call(
            "can",
            &[
                &cart,
                &Value::from("sylius_order_checkout"),
                &Value::from("complete"),
            ],
        )?,
        &php::sprintf(&[
            &Value::from("Order with %s token cannot be completed."),
            &order_token_value,
        ])?,
    ])?;
    this.get("stateMachine")?.call(
        "apply",
        &[
            &cart,
            &Value::from("sylius_order_checkout"),
            &Value::from("complete"),
        ],
    )?;
    this.get("eventBus")?.call(
        "dispatch",
        &[
            &construct(
                r"Sylius\Bundle\ApiBundle\Event\OrderCompleted",
                &[&cart.call("getTokenValue", &[])?],
            )?,
            &Value::from(php_array![construct(
                r"Symfony\Component\Messenger\Stamp\DispatchAfterCurrentBusStamp",
                &[]
            )?]),
        ],
    )?;
    Ok(cart)
}
