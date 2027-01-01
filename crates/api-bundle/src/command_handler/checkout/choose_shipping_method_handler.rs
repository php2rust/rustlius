//! `ChooseShippingMethodHandler`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ApiBundle/CommandHandler/Checkout/ChooseShippingMethodHandler.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str =
    r"Sylius\Bundle\ApiBundle\CommandHandler\Checkout\ChooseShippingMethodHandler";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
.import(&[r"Sylius\Abstraction\StateMachine\StateMachineInterface", r"Sylius\Bundle\ApiBundle\Command\Checkout\ChooseShippingMethod", r"Sylius\Component\Core\Model\OrderInterface", r"Sylius\Component\Core\Repository\OrderRepositoryInterface", r"Sylius\Component\Core\Repository\ShipmentRepositoryInterface", r"Sylius\Component\Core\Repository\ShippingMethodRepositoryInterface", r"Sylius\Component\Shipping\Checker\Eligibility\ShippingMethodEligibilityCheckerInterface"])
.property("private OrderRepositoryInterface $orderRepository")
.property("private ShippingMethodRepositoryInterface $shippingMethodRepository")
.property("private ShipmentRepositoryInterface $shipmentRepository")
.property("private ShippingMethodEligibilityCheckerInterface $eligibilityChecker")
.property("private StateMachineInterface $stateMachine")
.method("__construct(\
                 OrderRepositoryInterface $orderRepository, ShippingMethodRepositoryInterface \
                 $shippingMethodRepository, ShipmentRepositoryInterface $shipmentRepository, \
                 ShippingMethodEligibilityCheckerInterface $eligibilityChecker, \
                 StateMachineInterface $stateMachine)", constructor)
.method("__invoke(ChooseShippingMethod $chooseShippingMethod): OrderInterface", invoke)
.register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("orderRepository", args[0].clone())?;
    this.set("shippingMethodRepository", args[1].clone())?;
    this.set("shipmentRepository", args[2].clone())?;
    this.set("eligibilityChecker", args[3].clone())?;
    this.set("stateMachine", args[4].clone())?;
    Ok(Value::Null)
}

/// `__invoke()`.
fn invoke(this: &Value, args: &[Value]) -> Outcome {
    let choose_shipping_method = &args[0];
    let cart = this.get("orderRepository")?.call(
        "findOneBy",
        &[&Value::from(
            php_array!["tokenValue" => choose_shipping_method.get("orderTokenValue")?],
        )],
    )?;
    assert::not_null(&[&cart, &Value::from("Cart has not been found.")])?;
    assert::is_true(&[
        &this.get("stateMachine")?.call(
            "can",
            &[
                &cart,
                &Value::from("sylius_order_checkout"),
                &Value::from("select_shipping"),
            ],
        )?,
        &Value::from("Order cannot have shipment method assigned."),
    ])?;
    let shipping_method = this.get("shippingMethodRepository")?.call(
        "findOneBy",
        &[&Value::from(
            php_array!["code" => choose_shipping_method.get("shippingMethodCode")?],
        )],
    )?;
    assert::not_null(&[
        &shipping_method,
        &Value::from("Shipping method has not been found"),
    ])?;
    let shipment = this.get("shipmentRepository")?.call(
        "findOneByOrderId",
        &[
            &choose_shipping_method.get("shipmentId")?,
            &cart.call("getId", &[])?,
        ],
    )?;
    assert::not_null(&[
        &shipment,
        &Value::from("Can not find shipment with given identifier."),
    ])?;
    assert::is_true(&[
        &this
            .get("eligibilityChecker")?
            .call("isEligible", &[&shipment, &shipping_method])?,
        &Value::from("Given shipment is not eligible for provided shipping method."),
    ])?;
    shipment.call("setMethod", &[&shipping_method])?;
    this.get("stateMachine")?.call(
        "apply",
        &[
            &cart,
            &Value::from("sylius_order_checkout"),
            &Value::from("select_shipping"),
        ],
    )?;
    Ok(cart)
}
