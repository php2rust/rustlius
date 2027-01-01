//! `UserCartRecalculationListener`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ShopBundle/EventListener/UserCartRecalculationListener.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\ShopBundle\EventListener\UserCartRecalculationListener";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .import(&[
            r"Sylius\Bundle\CoreBundle\SectionResolver\SectionProviderInterface",
            r"Sylius\Bundle\UserBundle\Event\UserEvent",
            r"Sylius\Component\Order\Context\CartContextInterface",
            r"Sylius\Component\Order\Processor\OrderProcessorInterface",
            r"Symfony\Component\Security\Http\Event\InteractiveLoginEvent",
        ])
        .property("private CartContextInterface $cartContext")
        .property("private OrderProcessorInterface $orderProcessor")
        .property("private SectionProviderInterface $uriBasedSectionContext")
        .method(
            "__construct(\
                 CartContextInterface $cartContext, OrderProcessorInterface $orderProcessor, \
                 SectionProviderInterface $uriBasedSectionContext)",
            constructor,
        )
        .method(
            "recalculateCartWhileLogin(InteractiveLoginEvent|UserEvent $event): void",
            recalculate_cart_while_login,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("cartContext", args[0].clone())?;
    this.set("orderProcessor", args[1].clone())?;
    this.set("uriBasedSectionContext", args[2].clone())?;
    Ok(Value::Null)
}

/// `recalculateCartWhileLogin()`.
fn recalculate_cart_while_login(this: &Value, _: &[Value]) -> Outcome {
    let mut cart = Value::Null;
    if !this
        .get("uriBasedSectionContext")?
        .call("getSection", &[])?
        .is_a(r"Sylius\Bundle\ShopBundle\SectionResolver\ShopSection")
    {
        return Ok(Value::Null);
    }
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
    assert::is_instance_of(&[
        &cart,
        &Value::from(r"Sylius\Component\Core\Model\OrderInterface"),
    ])?;
    this.get("orderProcessor")?.call("process", &[&cart])?;
    Ok(Value::Null)
}
