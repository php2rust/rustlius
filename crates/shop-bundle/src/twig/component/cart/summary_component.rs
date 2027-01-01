//! `SummaryComponent`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ShopBundle/Twig/Component/Cart/SummaryComponent.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\ShopBundle\Twig\Component\Cart\SummaryComponent";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .uses(ux_components::default_action::default_action)
        .uses(twig_hooks_bundle::live_component::hookable_live_component::hookable_live_component)
        .uses(ui_bundle::twig::component::resource_live_prop::resource_live_prop)
        .uses(ui_bundle::twig::component::template_prop::template_prop)
        .import(&[
            r"Sylius\Component\Core\Repository\OrderRepositoryInterface",
            r"Sylius\Resource\Model\ResourceInterface",
        ])
        .property("?ResourceInterface $cart = null")
        .method(
            "__construct(OrderRepositoryInterface $orderRepository)",
            constructor,
        )
        .method("refreshCart(mixed $cartId): void", refresh_cart)
        .attribute("", "AsLiveComponent", &[])
        .attribute(
            "$cart",
            "LiveProp",
            &[
                ("hydrateWith", "hydrateResource".into()),
                ("dehydrateWith", "dehydrateResource".into()),
            ],
        )
        .attribute(
            "refreshCart",
            "LiveListener",
            &[("0", "sylius:shop:cart_changed".into())],
        )
        .attribute("refreshCart($cartId)", "LiveArg", &[])
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    let order_repository = &args[0];
    this.call("initialize", &[order_repository])?;
    Ok(Value::Null)
}

/// `refreshCart()`.
fn refresh_cart(this: &Value, _: &[Value]) -> Outcome {
    if this.get("cart")?.is_null() {
        return Ok(Value::Null);
    }
    this.set(
        "cart",
        this.call("hydrateResource", &[&this.get("cart")?.call("getId", &[])?])?,
    )?;
    Ok(Value::Null)
}
