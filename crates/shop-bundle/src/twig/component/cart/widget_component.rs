//! `WidgetComponent`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ShopBundle/Twig/Component/Cart/WidgetComponent.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\ShopBundle\Twig\Component\Cart\WidgetComponent";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .uses(ux_components::default_action::default_action)
        .uses(twig_hooks_bundle::live_component::hookable_live_component::hookable_live_component)
        .uses(ui_bundle::twig::component::template_prop::template_prop)
        .uses(ui_bundle::twig::component::resource_live_prop::resource_live_prop)
        .import(&[
            r"Sylius\Component\Core\Model\OrderInterface",
            r"Sylius\Component\Core\Repository\OrderRepositoryInterface",
            r"Sylius\Component\Order\Context\CartContextInterface",
            r"Sylius\Resource\Model\ResourceInterface",
        ])
        .property("?ResourceInterface $cart = null")
        .property("private bool $reRendered = false")
        .property("protected readonly CartContextInterface $cartContext")
        .method(
            "__construct(\
                 CartContextInterface $cartContext, OrderRepositoryInterface $orderRepository)",
            constructor,
        )
        .method("initializeCart(): void", initialize_cart)
        .method("refreshCart(mixed $cartId = null): void", refresh_cart)
        .method("markAsReRendered(): void", mark_as_re_rendered)
        .getter("isReRendered(): bool", "reRendered")
        .method("private getCart(): ?OrderInterface", get_cart)
        .attribute("", "AsLiveComponent", &[])
        .attribute(
            "$cart",
            "LiveProp",
            &[
                ("hydrateWith", "hydrateResource".into()),
                ("dehydrateWith", "dehydrateResource".into()),
            ],
        )
        .attribute("initializeCart", "PreMount", &[])
        .attribute(
            "refreshCart",
            "LiveListener",
            &[("0", "sylius:shop:cart_changed".into())],
        )
        .attribute(
            "refreshCart",
            "LiveListener",
            &[("0", "sylius:shop:cart_cleared".into())],
        )
        .attribute("refreshCart($cartId)", "LiveArg", &[])
        .attribute("markAsReRendered", "PreReRender", &[])
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("cartContext", args[0].clone())?;
    let order_repository = &args[1];
    this.call("initialize", &[order_repository])?;
    Ok(Value::Null)
}

/// `initializeCart()`.
fn initialize_cart(this: &Value, _: &[Value]) -> Outcome {
    this.set("cart", this.call("getCart", &[])?)?;
    Ok(Value::Null)
}

/// `refreshCart()`.
fn refresh_cart(this: &Value, _: &[Value]) -> Outcome {
    this.set("cart", this.call("getCart", &[])?)?;
    Ok(Value::Null)
}

/// `markAsReRendered()`.
fn mark_as_re_rendered(this: &Value, _: &[Value]) -> Outcome {
    this.set("reRendered", Value::from(true))?;
    Ok(Value::Null)
}

/// `getCart()`.
fn get_cart(this: &Value, _: &[Value]) -> Outcome {
    let mut cart = Value::Null;
    match php::attempt(|| {
        cart = this.get("cartContext")?.call("getCart", &[])?;
        Ok(())
    }) {
        Ok(()) => {}
        Err(thrown)
            if php::is_thrown(
                &thrown,
                &[r"Sylius\Component\Order\Context\CartNotFoundException"],
            ) =>
        {
            return Ok(Value::Null);
        }
        Err(thrown) => return Err(thrown),
    }
    Ok(cart)
}
