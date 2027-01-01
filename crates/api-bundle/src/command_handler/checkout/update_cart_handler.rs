//! `UpdateCartHandler`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ApiBundle/CommandHandler/Checkout/UpdateCartHandler.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\ApiBundle\CommandHandler\Checkout\UpdateCartHandler";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .import(&[
            r"Sylius\Bundle\ApiBundle\Assigner\OrderPromotionCodeAssignerInterface",
            r"Sylius\Bundle\ApiBundle\Command\Checkout\UpdateCart",
            r"Sylius\Bundle\ApiBundle\Modifier\OrderAddressModifierInterface",
            r"Sylius\Bundle\CoreBundle\Resolver\CustomerResolverInterface",
            r"Sylius\Component\Core\Model\OrderInterface",
            r"Sylius\Component\Core\Repository\OrderRepositoryInterface",
        ])
        .property("private OrderRepositoryInterface $orderRepository")
        .property("private OrderAddressModifierInterface $orderAddressModifier")
        .property("private OrderPromotionCodeAssignerInterface $orderPromotionCodeAssigner")
        .property("private CustomerResolverInterface $customerResolver")
        .method(
            "__construct(\
                 OrderRepositoryInterface $orderRepository, OrderAddressModifierInterface \
                 $orderAddressModifier, OrderPromotionCodeAssignerInterface \
                 $orderPromotionCodeAssigner, CustomerResolverInterface $customerResolver)",
            constructor,
        )
        .method("__invoke(UpdateCart $updateCart): OrderInterface", invoke)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("orderRepository", args[0].clone())?;
    this.set("orderAddressModifier", args[1].clone())?;
    this.set("orderPromotionCodeAssigner", args[2].clone())?;
    this.set("customerResolver", args[3].clone())?;
    Ok(Value::Null)
}

/// `__invoke()`.
fn invoke(this: &Value, args: &[Value]) -> Outcome {
    let update_cart = &args[0];
    let token_value = update_cart.get("orderTokenValue")?;
    let mut order = this.get("orderRepository")?.call(
        "findOneBy",
        &[&Value::from(
            php_array!["tokenValue" => token_value.clone()],
        )],
    )?;
    assert::not_null(&[
        &order,
        &php::sprintf(&[
            &Value::from("Order with %s token has not been found."),
            &token_value,
        ])?,
    ])?;
    if update_cart.get("email")?.is_truthy() {
        order.call(
            "setCustomer",
            &[&this
                .get("customerResolver")?
                .call("resolve", &[&update_cart.get("email")?])?],
        )?;
    }
    let billing_address = update_cart.get("billingAddress")?;
    let shipping_address = update_cart.get("shippingAddress")?;
    if billing_address.is_truthy() || shipping_address.is_truthy() {
        order = this
            .get("orderAddressModifier")?
            .call("modify", &[&order, &billing_address, &shipping_address])?;
    }
    this.get("orderPromotionCodeAssigner")?
        .call("assign", &[&order, &update_cart.get("couponCode")?])
}
