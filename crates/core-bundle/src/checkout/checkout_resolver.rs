//! `CheckoutResolver`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/Checkout/CheckoutResolver.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\CoreBundle\Checkout\CheckoutResolver";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Symfony\Component\EventDispatcher\EventSubscriberInterface"])
        .import(&[
            r"Sylius\Abstraction\StateMachine\StateMachineInterface",
            r"Sylius\Component\Order\Context\CartContextInterface",
            r"Symfony\Component\HttpFoundation\Request",
            r"Symfony\Component\HttpFoundation\RequestMatcherInterface",
            r"Symfony\Component\HttpKernel\Event\RequestEvent",
        ])
        .property("private CartContextInterface $cartContext")
        .property("private CheckoutStateUrlGeneratorInterface $urlGenerator")
        .property("private RequestMatcherInterface $requestMatcher")
        .property("private StateMachineInterface $stateMachine")
        .method(
            "__construct(\
                 CartContextInterface $cartContext, CheckoutStateUrlGeneratorInterface \
                 $urlGenerator, RequestMatcherInterface $requestMatcher, StateMachineInterface \
                 $stateMachine)",
            constructor,
        )
        .method("static getSubscribedEvents(): array", get_subscribed_events)
        .method(
            "onKernelRequest(RequestEvent $event): void",
            on_kernel_request,
        )
        .method(
            "private getRequestedGraph(Request $request): ?string",
            get_requested_graph,
        )
        .method(
            "private getRequestedTransition(Request $request): ?string",
            get_requested_transition,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("cartContext", args[0].clone())?;
    this.set("urlGenerator", args[1].clone())?;
    this.set("requestMatcher", args[2].clone())?;
    this.set("stateMachine", args[3].clone())?;
    Ok(Value::Null)
}

/// `getSubscribedEvents()`.
fn get_subscribed_events(_: &Value, _: &[Value]) -> Outcome {
    Ok(Value::from(
        php_array!["kernel.request" => "onKernelRequest"],
    ))
}

/// `onKernelRequest()`.
fn on_kernel_request(this: &Value, args: &[Value]) -> Outcome {
    let event = &args[0];
    if !event.call("isMainRequest", &[])?.is_truthy() {
        return Ok(Value::Null);
    }
    let request = event.call("getRequest", &[])?;
    if !this
        .get("requestMatcher")?
        .call("matches", &[&request])?
        .is_truthy()
    {
        return Ok(Value::Null);
    }
    let order = this.get("cartContext")?.call("getCart", &[])?;
    if order.call("isEmpty", &[])?.is_truthy() {
        event.call(
            "setResponse",
            &[&construct(
                r"Symfony\Component\HttpFoundation\RedirectResponse",
                &[&this.get("urlGenerator")?.call("generateForCart", &[])?],
            )?],
        )?;
        return Ok(Value::Null);
    }
    let graph = this.call("getRequestedGraph", &[&request])?;
    let transition = this.call("getRequestedTransition", &[&request])?;
    if graph.is_null() || transition.is_null() {
        return Ok(Value::Null);
    }
    if this
        .get("stateMachine")?
        .call("can", &[&order, &graph, &transition])?
        .is_truthy()
    {
        return Ok(Value::Null);
    }
    event.call(
        "setResponse",
        &[&construct(
            r"Symfony\Component\HttpFoundation\RedirectResponse",
            &[&this
                .get("urlGenerator")?
                .call("generateForOrderCheckoutState", &[&order])?],
        )?],
    )?;
    Ok(Value::Null)
}

/// `getRequestedGraph()`.
fn get_requested_graph(_: &Value, args: &[Value]) -> Outcome {
    let request = &args[0];
    Ok(
        match request
            .get("attributes")?
            .call(
                "get",
                &[&Value::from("_sylius"), &Value::from(PhpArray::new())],
            )?
            .item(&Value::from("state_machine"))?
            .item(&Value::from("graph"))?
        {
            Value::Null => Value::Null,
            value => value,
        },
    )
}

/// `getRequestedTransition()`.
fn get_requested_transition(_: &Value, args: &[Value]) -> Outcome {
    let request = &args[0];
    Ok(
        match request
            .get("attributes")?
            .call(
                "get",
                &[&Value::from("_sylius"), &Value::from(PhpArray::new())],
            )?
            .item(&Value::from("state_machine"))?
            .item(&Value::from("transition"))?
        {
            Value::Null => Value::Null,
            value => value,
        },
    )
}
