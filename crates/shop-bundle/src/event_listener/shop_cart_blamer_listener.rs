//! `ShopCartBlamerListener`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ShopBundle/EventListener/ShopCartBlamerListener.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\ShopBundle\EventListener\ShopCartBlamerListener";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .import(&[
            r"Sylius\Bundle\CoreBundle\SectionResolver\SectionProviderInterface",
            r"Sylius\Bundle\UserBundle\Event\UserEvent",
            r"Sylius\Component\Core\Model\OrderInterface",
            r"Sylius\Component\Core\Model\ShopUserInterface",
            r"Sylius\Component\Order\Context\CartContextInterface",
            r"Symfony\Component\Security\Http\Event\InteractiveLoginEvent",
        ])
        .property("private CartContextInterface $cartContext")
        .property("private SectionProviderInterface $uriBasedSectionContext")
        .method(
            "__construct(\
                 CartContextInterface $cartContext, SectionProviderInterface \
                 $uriBasedSectionContext)",
            constructor,
        )
        .method(
            "onImplicitLogin(UserEvent $userEvent): void",
            on_implicit_login,
        )
        .method(
            "onInteractiveLogin(InteractiveLoginEvent $interactiveLoginEvent): void",
            on_interactive_login,
        )
        .method("private blame(ShopUserInterface $user): void", blame)
        .method("private getCart(): ?OrderInterface", get_cart)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("cartContext", args[0].clone())?;
    this.set("uriBasedSectionContext", args[1].clone())?;
    Ok(Value::Null)
}

/// `onImplicitLogin()`.
fn on_implicit_login(this: &Value, args: &[Value]) -> Outcome {
    let user_event = &args[0];
    if !this
        .get("uriBasedSectionContext")?
        .call("getSection", &[])?
        .is_a(r"Sylius\Bundle\ShopBundle\SectionResolver\ShopSection")
    {
        return Ok(Value::Null);
    }
    let user = user_event.call("getUser", &[])?;
    if !user.is_a(r"Sylius\Component\Core\Model\ShopUserInterface") {
        return Ok(Value::Null);
    }
    this.call("blame", &[&user])?;
    Ok(Value::Null)
}

/// `onInteractiveLogin()`.
fn on_interactive_login(this: &Value, args: &[Value]) -> Outcome {
    let interactive_login_event = &args[0];
    let section = this
        .get("uriBasedSectionContext")?
        .call("getSection", &[])?;
    if !section.is_a(r"Sylius\Bundle\ShopBundle\SectionResolver\ShopSection") {
        return Ok(Value::Null);
    }
    let user = interactive_login_event
        .call("getAuthenticationToken", &[])?
        .call("getUser", &[])?;
    if !user.is_a(r"Sylius\Component\Core\Model\ShopUserInterface") {
        return Ok(Value::Null);
    }
    this.call("blame", &[&user])?;
    Ok(Value::Null)
}

/// `blame()`.
fn blame(this: &Value, args: &[Value]) -> Outcome {
    let user = &args[0];
    let cart = this.call("getCart", &[])?;
    if cart.is_null() || !cart.call("getCustomer", &[])?.is_null() {
        return Ok(Value::Null);
    }
    cart.call(
        "setCustomerWithAuthorization",
        &[&user.call("getCustomer", &[])?],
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
