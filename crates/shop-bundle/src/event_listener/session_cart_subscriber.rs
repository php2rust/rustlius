//! `SessionCartSubscriber`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ShopBundle/EventListener/SessionCartSubscriber.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\ShopBundle\EventListener\SessionCartSubscriber";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Symfony\Component\EventDispatcher\EventSubscriberInterface"])
        .import(&[
            r"Sylius\Component\Core\Storage\CartStorageInterface",
            r"Sylius\Component\Order\Context\CartContextInterface",
            r"Symfony\Component\HttpKernel\Event\ResponseEvent",
        ])
        .property("private CartContextInterface $cartContext")
        .property("private CartStorageInterface $cartStorage")
        .method(
            "__construct(CartContextInterface $cartContext, CartStorageInterface $cartStorage)",
            constructor,
        )
        .method("static getSubscribedEvents(): array", get_subscribed_events)
        .method(
            "onKernelResponse(ResponseEvent $event): void",
            on_kernel_response,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("cartContext", args[0].clone())?;
    this.set("cartStorage", args[1].clone())?;
    Ok(Value::Null)
}

/// `getSubscribedEvents()`.
fn get_subscribed_events(_: &Value, _: &[Value]) -> Outcome {
    Ok(Value::from(
        php_array!["kernel.response" => Value::from(php_array!["onKernelResponse"])],
    ))
}

/// `onKernelResponse()`.
fn on_kernel_response(this: &Value, args: &[Value]) -> Outcome {
    let event = &args[0];
    let mut cart = Value::Null;
    if !event.call("isMainRequest", &[])?.is_truthy() {
        return Ok(Value::Null);
    }
    let request = event.call("getRequest", &[])?;
    if !request.call("hasSession", &[])?.is_truthy()
        || !request
            .call("getSession", &[])?
            .call("isStarted", &[])?
            .is_truthy()
    {
        return Ok(Value::Null);
    }
    match php::attempt(|| {
        cart = this.get("cartContext")?.call("getCart", &[])?;
        assert::is_instance_of(&[
            &cart,
            &Value::from(r"Sylius\Component\Core\Model\OrderInterface"),
        ])?;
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
    if !cart.call("getId", &[])?.is_null() && !cart.call("getChannel", &[])?.is_null() {
        this.get("cartStorage")?
            .call("setForChannel", &[&cart.call("getChannel", &[])?, &cart])?;
    }
    Ok(Value::Null)
}
