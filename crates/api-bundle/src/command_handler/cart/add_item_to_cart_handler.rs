//! `AddItemToCartHandler`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ApiBundle/CommandHandler/Cart/AddItemToCartHandler.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\ApiBundle\CommandHandler\Cart\AddItemToCartHandler";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .import(&[
            r"Sylius\Bundle\ApiBundle\Command\Cart\AddItemToCart",
            r"Sylius\Bundle\ApiBundle\Context\UserContextInterface",
            r"Sylius\Component\Core\Factory\CartItemFactoryInterface",
            r"Sylius\Component\Core\Model\OrderInterface",
            r"Sylius\Component\Core\Repository\OrderRepositoryInterface",
            r"Sylius\Component\Core\Repository\ProductVariantRepositoryInterface",
            r"Sylius\Component\Order\Modifier\OrderItemQuantityModifierInterface",
            r"Sylius\Component\Order\Modifier\OrderModifierInterface",
        ])
        .property("private OrderRepositoryInterface $orderRepository")
        .property("private ProductVariantRepositoryInterface $productVariantRepository")
        .property("private OrderModifierInterface $orderModifier")
        .property("private CartItemFactoryInterface $cartItemFactory")
        .property("private OrderItemQuantityModifierInterface $orderItemQuantityModifier")
        .property("private ?UserContextInterface $userContext")
        .method(
            "__construct(\
                 OrderRepositoryInterface $orderRepository, ProductVariantRepositoryInterface \
                 $productVariantRepository, OrderModifierInterface $orderModifier, \
                 CartItemFactoryInterface $cartItemFactory, OrderItemQuantityModifierInterface \
                 $orderItemQuantityModifier, ?UserContextInterface $userContext = null)",
            constructor,
        )
        .method(
            "__invoke(AddItemToCart $addItemToCart): OrderInterface",
            invoke,
        )
        .method(
            "private assertCartAccessible(OrderInterface $cart): void",
            assert_cart_accessible,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("orderRepository", args[0].clone())?;
    this.set("productVariantRepository", args[1].clone())?;
    this.set("orderModifier", args[2].clone())?;
    this.set("cartItemFactory", args[3].clone())?;
    this.set("orderItemQuantityModifier", args[4].clone())?;
    this.set("userContext", args[5].clone())?;
    Ok(Value::Null)
}

/// `__invoke()`.
fn invoke(this: &Value, args: &[Value]) -> Outcome {
    let add_item_to_cart = &args[0];
    let product_variant = this.get("productVariantRepository")?.call(
        "findOneBy",
        &[&Value::from(
            php_array!["code" => add_item_to_cart.get("productVariantCode")?],
        )],
    )?;
    if product_variant.is_null() {
        return Err(php::exception(
            r"Sylius\Bundle\ApiBundle\Exception\ProductVariantUnprocessableException",
            &[],
        )?);
    }
    let cart = this.get("orderRepository")?.call(
        "findCartByTokenValue",
        &[&add_item_to_cart.get("orderTokenValue")?],
    )?;
    if cart.is_null() {
        return Err(php::exception(
            r"Sylius\Bundle\ApiBundle\Exception\UnprocessableCartException",
            &[],
        )?);
    }
    this.call("assertCartAccessible", &[&cart])?;
    let cart_item = this.get("cartItemFactory")?.call("createNew", &[])?;
    cart_item.call("setVariant", &[&product_variant])?;
    this.get("orderItemQuantityModifier")?
        .call("modify", &[&cart_item, &add_item_to_cart.get("quantity")?])?;
    this.get("orderModifier")?
        .call("addToOrder", &[&cart, &cart_item])?;
    Ok(cart)
}

/// `assertCartAccessible()`.
fn assert_cart_accessible(this: &Value, args: &[Value]) -> Outcome {
    let cart = &args[0];
    if this.get("userContext")?.is_null() {
        return Ok(Value::Null);
    }
    if cart.call("isCreatedByGuest", &[])?.is_truthy() {
        return Ok(Value::Null);
    }
    let cart_customer = cart.call("getCustomer", &[])?;
    if cart_customer.is_null() || cart_customer.call("getUser", &[])?.is_null() {
        return Ok(Value::Null);
    }
    let current_user = this.get("userContext")?.call("getUser", &[])?;
    if current_user.is_a(r"Sylius\Component\Core\Model\ShopUserInterface")
        && same(
            &match current_user.call("getCustomer", &[])? {
                Value::Null => Value::Null,
                object => object.call("getId", &[])?,
            },
            &cart_customer.call("getId", &[])?,
        )
    {
        return Ok(Value::Null);
    }
    Err(php::exception(
        r"Symfony\Component\HttpKernel\Exception\NotFoundHttpException",
        &[&Value::from("Cart not found.")],
    )?)
}
