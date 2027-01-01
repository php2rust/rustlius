//! `CartItemFactory`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Core/Factory/CartItemFactory.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Core\Factory\CartItemFactory";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[
            r"Sylius\Component\Core\Factory\CartItemFactoryInterface",
            r"Sylius\Resource\Factory\FactoryInterface",
        ])
        .import(&[
            r"Sylius\Component\Core\Model\OrderInterface",
            r"Sylius\Component\Core\Model\OrderItemInterface",
            r"Sylius\Component\Core\Model\ProductInterface",
            r"Sylius\Component\Order\Modifier\OrderItemQuantityModifierInterface",
            r"Sylius\Component\Product\Resolver\ProductVariantResolverInterface",
            r"Sylius\Resource\Factory\FactoryInterface",
        ])
        .property("private FactoryInterface $decoratedFactory")
        .property("private ProductVariantResolverInterface $variantResolver")
        .property("private OrderItemQuantityModifierInterface $orderItemQuantityModifier")
        .method(
            "__construct(\
                 FactoryInterface $decoratedFactory, ProductVariantResolverInterface \
                 $variantResolver, OrderItemQuantityModifierInterface \
                 $orderItemQuantityModifier)",
            constructor,
        )
        .method("createNew(): OrderItemInterface", create_new)
        .method(
            "createForProduct(ProductInterface $product): OrderItemInterface",
            create_for_product,
        )
        .method(
            "createForCart(OrderInterface $order): OrderItemInterface",
            create_for_cart,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("decoratedFactory", args[0].clone())?;
    this.set("variantResolver", args[1].clone())?;
    this.set("orderItemQuantityModifier", args[2].clone())?;
    Ok(Value::Null)
}

/// `createNew()`.
fn create_new(this: &Value, _: &[Value]) -> Outcome {
    this.get("decoratedFactory")?.call("createNew", &[])
}

/// `createForProduct()`.
fn create_for_product(this: &Value, args: &[Value]) -> Outcome {
    let product = &args[0];
    let cart_item = this.call("createNew", &[])?;
    let variant = this
        .get("variantResolver")?
        .call("getVariant", &[product])?;
    assert::null_or_is_instance_of(&[
        &variant,
        &Value::from(r"Sylius\Component\Core\Model\ProductVariantInterface"),
    ])?;
    cart_item.call("setVariant", &[&variant])?;
    this.get("orderItemQuantityModifier")?
        .call("modify", &[&cart_item, &Value::from(1)])?;
    Ok(cart_item)
}

/// `createForCart()`.
fn create_for_cart(this: &Value, args: &[Value]) -> Outcome {
    let order = &args[0];
    let cart_item = this.call("createNew", &[])?;
    cart_item.call("setOrder", &[order])?;
    Ok(cart_item)
}
