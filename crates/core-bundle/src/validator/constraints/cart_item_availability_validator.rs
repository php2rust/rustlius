//! `CartItemAvailabilityValidator`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/Validator/Constraints/CartItemAvailabilityValidator.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str =
    r"Sylius\Bundle\CoreBundle\Validator\Constraints\CartItemAvailabilityValidator";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Symfony\Component\Validator\ConstraintValidator")
        .import(&[
            r"Sylius\Component\Core\Model\OrderItemInterface",
            r"Sylius\Component\Inventory\Checker\AvailabilityCheckerInterface",
            r"Sylius\Component\Order\Model\OrderInterface",
            r"Symfony\Component\Validator\Constraint",
        ])
        .property("private AvailabilityCheckerInterface $availabilityChecker")
        .method(
            "__construct(AvailabilityCheckerInterface $availabilityChecker)",
            constructor,
        )
        .method(
            "validate(mixed $value, Constraint $constraint): void",
            validate,
        )
        .method(
            "private getExistingCartItemQuantityFromCart(\
                 OrderInterface $cart, OrderItemInterface $cartItem): int",
            get_existing_cart_item_quantity_from_cart,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("availabilityChecker", args[0].clone())?;
    Ok(Value::Null)
}

/// `validate()`.
fn validate(this: &Value, args: &[Value]) -> Outcome {
    let value = &args[0];
    let constraint = &args[1];
    assert::is_instance_of(&[
        value,
        &Value::from(r"Sylius\Bundle\OrderBundle\Controller\AddToCartCommandInterface"),
    ])?;
    assert::is_instance_of(&[
        constraint,
        &Value::from(r"Sylius\Bundle\CoreBundle\Validator\Constraints\CartItemAvailability"),
    ])?;
    let cart_item = value.call("getCartItem", &[])?;
    let variant = cart_item.call("getVariant", &[])?;
    if variant.is_null() {
        return Ok(Value::Null);
    }
    let is_stock_sufficient = this.get("availabilityChecker")?.call(
        "isStockSufficient",
        &[
            &variant,
            &ops::add(
                &cart_item.call("getQuantity", &[])?,
                &this.call(
                    "getExistingCartItemQuantityFromCart",
                    &[&value.call("getCart", &[])?, &cart_item],
                )?,
            )?,
        ],
    )?;
    if !is_stock_sufficient.is_truthy() {
        this.get("context")?
            .call("buildViolation", &[&constraint.get("message")?])?
            .call(
                "setParameter",
                &[
                    &Value::from("%itemName%"),
                    &cart_item
                        .call("getVariant", &[])?
                        .call("getInventoryName", &[])?,
                ],
            )?
            .call("atPath", &[&Value::from("cartItem.quantity")])?
            .call("addViolation", &[])?;
    }
    Ok(Value::Null)
}

/// `getExistingCartItemQuantityFromCart()`.
fn get_existing_cart_item_quantity_from_cart(_: &Value, args: &[Value]) -> Outcome {
    let cart = &args[0];
    let cart_item = &args[1];
    for (_, existing_cart_item) in cart.call("getItems", &[])?.pairs()? {
        if existing_cart_item.call("equals", &[cart_item])?.is_truthy() {
            return existing_cart_item.call("getQuantity", &[]);
        }
    }
    Ok(Value::from(0))
}
