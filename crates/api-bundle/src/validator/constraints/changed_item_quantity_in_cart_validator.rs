//! `ChangedItemQuantityInCartValidator`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ApiBundle/Validator/Constraints/ChangedItemQuantityInCartValidator.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str =
    r"Sylius\Bundle\ApiBundle\Validator\Constraints\ChangedItemQuantityInCartValidator";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Symfony\Component\Validator\ConstraintValidator")
        .import(&[
            r"Sylius\Component\Core\Repository\OrderItemRepositoryInterface",
            r"Sylius\Component\Core\Repository\OrderRepositoryInterface",
            r"Sylius\Component\Inventory\Checker\AvailabilityCheckerInterface",
            r"Symfony\Component\Validator\Constraint",
        ])
        .property("private readonly OrderItemRepositoryInterface $orderItemRepository")
        .property("private readonly OrderRepositoryInterface $orderRepository")
        .property("private readonly AvailabilityCheckerInterface $availabilityChecker")
        .method(
            "__construct(\
                 OrderItemRepositoryInterface $orderItemRepository, OrderRepositoryInterface \
                 $orderRepository, AvailabilityCheckerInterface $availabilityChecker)",
            constructor,
        )
        .method(
            "validate(mixed $value, Constraint $constraint): void",
            validate,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("orderItemRepository", args[0].clone())?;
    this.set("orderRepository", args[1].clone())?;
    this.set("availabilityChecker", args[2].clone())?;
    Ok(Value::Null)
}

/// `validate()`.
fn validate(this: &Value, args: &[Value]) -> Outcome {
    let value = &args[0];
    let constraint = &args[1];
    assert::is_instance_of(&[
        value,
        &Value::from(r"Sylius\Bundle\ApiBundle\Command\Cart\ChangeItemQuantityInCart"),
    ])?;
    assert::is_instance_of(&[
        constraint,
        &Value::from(r"Sylius\Bundle\ApiBundle\Validator\Constraints\ChangedItemQuantityInCart"),
    ])?;
    let order_item = this.get("orderItemRepository")?.call(
        "findOneByIdAndCartTokenValue",
        &[&value.get("orderItemId")?, &value.get("orderTokenValue")?],
    )?;
    if order_item.is_null() {
        return Err(php::exception(
            r"Sylius\Bundle\ApiBundle\Exception\OrderItemNotFoundException",
            &[],
        )?);
    }
    let product_variant = order_item.call("getVariant", &[])?;
    if product_variant.is_null() {
        this.get("context")?.call(
            "addViolation",
            &[
                &constraint.get("productVariantNotLongerAvailableMessage")?,
                &Value::from(
                    php_array!["%productVariantName%" => order_item.call("getVariantName", &[])?],
                ),
            ],
        )?;
        return Ok(Value::Null);
    }
    let product_variant_code = product_variant.call("getCode", &[])?;
    let product = product_variant.call("getProduct", &[])?;
    if !product.call("isEnabled", &[])?.is_truthy() {
        this.get("context")?.call(
            "addViolation",
            &[
                &constraint.get("productNotExistMessage")?,
                &Value::from(php_array!["%productName%" => product.call("getName", &[])?]),
            ],
        )?;
        return Ok(Value::Null);
    }
    if !product_variant.call("isEnabled", &[])?.is_truthy() {
        this.get("context")?.call(
            "addViolation",
            &[
                &constraint.get("productVariantNotLongerAvailableMessage")?,
                &Value::from(
                    php_array!["%productVariantName%" => order_item.call("getVariantName", &[])?],
                ),
            ],
        )?;
        return Ok(Value::Null);
    }
    if !this
        .get("availabilityChecker")?
        .call(
            "isStockSufficient",
            &[&product_variant, &value.get("quantity")?],
        )?
        .is_truthy()
    {
        this.get("context")?.call(
            "addViolation",
            &[
                &constraint.get("productVariantNotSufficientMessage")?,
                &Value::from(php_array!["%productVariantCode%" => product_variant_code.clone()]),
            ],
        )?;
        return Ok(Value::Null);
    }
    let cart = this
        .get("orderRepository")?
        .call("findCartByTokenValue", &[&value.get("orderTokenValue")?])?;
    assert::not_null(&[&cart])?;
    let channel = cart.call("getChannel", &[])?;
    assert::not_null(&[&channel])?;
    if !product.call("hasChannel", &[&channel])?.is_truthy() {
        this.get("context")?.call(
            "addViolation",
            &[
                &constraint.get("productNotExistMessage")?,
                &Value::from(php_array!["%productName%" => product.call("getName", &[])?]),
            ],
        )?;
    }
    Ok(Value::Null)
}
