//! `AddingEligibleProductVariantToCartValidator`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ApiBundle/Validator/Constraints/AddingEligibleProductVariantToCartValidator.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str =
    r"Sylius\Bundle\ApiBundle\Validator\Constraints\AddingEligibleProductVariantToCartValidator";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Symfony\Component\Validator\ConstraintValidator")
        .import(&[
            r"Sylius\Component\Core\Model\OrderInterface",
            r"Sylius\Component\Core\Model\ProductVariantInterface",
            r"Sylius\Component\Core\Repository\OrderRepositoryInterface",
            r"Sylius\Component\Inventory\Checker\AvailabilityCheckerInterface",
            r"Sylius\Component\Product\Repository\ProductVariantRepositoryInterface",
            r"Symfony\Component\Validator\Constraint",
        ])
        .property("private readonly ProductVariantRepositoryInterface $productVariantRepository")
        .property("private readonly OrderRepositoryInterface $orderRepository")
        .property("private readonly AvailabilityCheckerInterface $availabilityChecker")
        .method(
            "__construct(\
                 ProductVariantRepositoryInterface $productVariantRepository, \
                 OrderRepositoryInterface $orderRepository, AvailabilityCheckerInterface \
                 $availabilityChecker)",
            constructor,
        )
        .method(
            "validate(mixed $value, Constraint $constraint): void",
            validate,
        )
        .method(
            "private getExistingCartItemQuantityFromCart(\
                 OrderInterface $cart, ProductVariantInterface $productVariant): int",
            get_existing_cart_item_quantity_from_cart,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("productVariantRepository", args[0].clone())?;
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
        &Value::from(r"Sylius\Bundle\ApiBundle\Command\Cart\AddItemToCart"),
    ])?;
    assert::is_instance_of(&[
        constraint,
        &Value::from(
            r"Sylius\Bundle\ApiBundle\Validator\Constraints\AddingEligibleProductVariantToCart",
        ),
    ])?;
    let cart = this
        .get("orderRepository")?
        .call("findCartByTokenValue", &[&value.get("orderTokenValue")?])?;
    if cart.is_null() {
        return Ok(Value::Null);
    }
    let product_variant = this.get("productVariantRepository")?.call(
        "findOneBy",
        &[&Value::from(
            php_array!["code" => value.get("productVariantCode")?],
        )],
    )?;
    if product_variant.is_null() {
        this.get("context")?.call(
            "addViolation",
            &[
                &constraint.get("productVariantNotExistMessage")?,
                &Value::from(
                    php_array!["%productVariantCode%" => value.get("productVariantCode")?],
                ),
            ],
        )?;
        return Ok(Value::Null);
    }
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
                &constraint.get("productVariantNotExistMessage")?,
                &Value::from(
                    php_array!["%productVariantCode%" => product_variant.call("getCode", &[])?],
                ),
            ],
        )?;
        return Ok(Value::Null);
    }
    if !this
        .get("availabilityChecker")?
        .call(
            "isStockSufficient",
            &[
                &product_variant,
                &ops::add(
                    &value.get("quantity")?,
                    &this.call(
                        "getExistingCartItemQuantityFromCart",
                        &[&cart, &product_variant],
                    )?,
                )?,
            ],
        )?
        .is_truthy()
    {
        this.get("context")?.call(
            "addViolation",
            &[
                &constraint.get("productVariantNotSufficientMessage")?,
                &Value::from(
                    php_array!["%productVariantCode%" => product_variant.call("getCode", &[])?],
                ),
            ],
        )?;
        return Ok(Value::Null);
    }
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

/// `getExistingCartItemQuantityFromCart()`.
fn get_existing_cart_item_quantity_from_cart(_: &Value, args: &[Value]) -> Outcome {
    let cart = &args[0];
    let product_variant = &args[1];
    for (_, existing_cart_item) in cart.call("getItems", &[])?.pairs()? {
        if same(
            &existing_cart_item
                .call("getVariant", &[])?
                .call("getCode", &[])?,
            &product_variant.call("getCode", &[])?,
        ) && product_variant.call("isTracked", &[])?.is_truthy()
        {
            return existing_cart_item.call("getQuantity", &[]);
        }
    }
    Ok(Value::from(0))
}
