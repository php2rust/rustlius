//! `ApiCartBlamerListener`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ApiBundle/EventListener/ApiCartBlamerListener.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\ApiBundle\EventListener\ApiCartBlamerListener";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .import(&[
            r"Sylius\Bundle\CoreBundle\SectionResolver\SectionProviderInterface",
            r"Sylius\Component\Core\Model\OrderInterface",
            r"Sylius\Component\Order\Context\CartContextInterface",
            r"Symfony\Component\Messenger\MessageBusInterface",
            r"Symfony\Component\Security\Http\Event\LoginSuccessEvent",
        ])
        .property("private CartContextInterface $cartContext")
        .property("private SectionProviderInterface $uriBasedSectionContext")
        .property("private MessageBusInterface $commandBus")
        .method(
            "__construct(\
                 CartContextInterface $cartContext, SectionProviderInterface \
                 $uriBasedSectionContext, MessageBusInterface $commandBus)",
            constructor,
        )
        .method(
            "onLoginSuccess(LoginSuccessEvent $loginSuccessEvent): void",
            on_login_success,
        )
        .method("private getCart(): ?OrderInterface", get_cart)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("cartContext", args[0].clone())?;
    this.set("uriBasedSectionContext", args[1].clone())?;
    this.set("commandBus", args[2].clone())?;
    Ok(Value::Null)
}

/// `onLoginSuccess()`.
fn on_login_success(this: &Value, args: &[Value]) -> Outcome {
    let login_success_event = &args[0];
    if !this
        .get("uriBasedSectionContext")?
        .call("getSection", &[])?
        .is_a(r"Sylius\Bundle\ApiBundle\SectionResolver\ShopApiOrdersSubSection")
    {
        return Ok(Value::Null);
    }
    let user = login_success_event
        .call("getAuthenticatedToken", &[])?
        .call("getUser", &[])?;
    if !user.is_a(r"Sylius\Component\Core\Model\ShopUserInterface") {
        return Ok(Value::Null);
    }
    let cart = this.call("getCart", &[])?;
    if cart.is_null() || !cart.call("isCreatedByGuest", &[])?.is_truthy() {
        return Ok(Value::Null);
    }
    this.get("commandBus")?.call(
        "dispatch",
        &[&construct(
            r"Sylius\Bundle\ApiBundle\Command\Cart\BlameCart",
            &[
                &user.call("getEmail", &[])?,
                &cart.call("getTokenValue", &[])?,
            ],
        )?],
    )?;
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
    if !cart.is_a(r"Sylius\Component\Core\Model\OrderInterface") {
        return Err(resource::exception::unexpected_type(&[
            &cart,
            &Value::from(r"Sylius\Component\Core\Model\OrderInterface"),
        ])?);
    }
    Ok(cart)
}
