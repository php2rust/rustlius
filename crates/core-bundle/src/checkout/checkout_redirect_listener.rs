//! `CheckoutRedirectListener`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/Checkout/CheckoutRedirectListener.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\CoreBundle\Checkout\CheckoutRedirectListener";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .import(&[
            r"Sylius\Resource\Symfony\EventDispatcher\GenericEvent",
            r"Symfony\Component\HttpFoundation\RequestMatcherInterface",
            r"Symfony\Component\HttpFoundation\RequestStack",
        ])
        .property("private RequestStack $requestStack")
        .property("private CheckoutStateUrlGeneratorInterface $checkoutStateUrlGenerator")
        .property("private RequestMatcherInterface $requestMatcher")
        .method(
            "__construct(\
                 RequestStack $requestStack, CheckoutStateUrlGeneratorInterface \
                 $checkoutStateUrlGenerator, RequestMatcherInterface $requestMatcher)",
            constructor,
        )
        .method(
            "handleCheckoutRedirect(GenericEvent $event): void",
            handle_checkout_redirect,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("requestStack", args[0].clone())?;
    this.set("checkoutStateUrlGenerator", args[1].clone())?;
    this.set("requestMatcher", args[2].clone())?;
    Ok(Value::Null)
}

/// `handleCheckoutRedirect()`.
fn handle_checkout_redirect(this: &Value, args: &[Value]) -> Outcome {
    let event = &args[0];
    let request = this.get("requestStack")?.call("getCurrentRequest", &[])?;
    if request.is_null()
        || !this
            .get("requestMatcher")?
            .call("matches", &[&request])?
            .is_truthy()
        || request
            .get("attributes")?
            .call(
                "get",
                &[&Value::from("_sylius"), &Value::from(PhpArray::new())],
            )?
            .has_item(&Value::from("redirect"))?
    {
        return Ok(Value::Null);
    }
    let order = event.call("getSubject", &[])?;
    assert::is_instance_of(&[
        &order,
        &Value::from(r"Sylius\Component\Core\Model\OrderInterface"),
    ])?;
    event.call(
        "setResponse",
        &[&construct(
            r"Symfony\Component\HttpFoundation\RedirectResponse",
            &[&this
                .get("checkoutStateUrlGenerator")?
                .call("generateForOrderCheckoutState", &[&order])?],
        )?],
    )?;
    Ok(Value::Null)
}
