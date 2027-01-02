//! `OrderController`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/OrderBundle/Controller/OrderController.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\OrderBundle\Controller\OrderController";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Sylius\Bundle\ResourceBundle\Controller\ResourceController")
        .import(&[
            r"Sylius\Bundle\OrderBundle\Resetter\CartChangesResetterInterface",
            r"Sylius\Component\Order\Context\CartContextInterface",
            r"Sylius\Component\Order\Model\OrderInterface",
            r"Sylius\Component\Order\Repository\OrderRepositoryInterface",
            r"Symfony\Component\EventDispatcher\EventDispatcherInterface",
            r"Symfony\Component\HttpFoundation\Request",
            r"Symfony\Component\HttpFoundation\Response",
        ])
        .method("summaryAction(Request $request): Response", summary_action)
        .method("saveAction(Request $request): Response", save_action)
        .method(
            "protected getCurrentCart(): OrderInterface",
            get_current_cart,
        )
        .method("protected getContext(): CartContextInterface", get_context)
        .method(
            "protected getOrderRepository(): OrderRepositoryInterface",
            get_order_repository,
        )
        .method(
            "protected getCartResetter(): CartChangesResetterInterface",
            get_cart_resetter,
        )
        .method(
            "protected getEventDispatcher(): EventDispatcherInterface",
            get_event_dispatcher,
        )
        .register();
}

/// `summaryAction()`.
fn summary_action(this: &Value, args: &[Value]) -> Outcome {
    let request = &args[0];
    let configuration = this
        .get("requestConfigurationFactory")?
        .call("create", &[&this.get("metadata")?, request])?;
    let mut cart = this.call("getCurrentCart", &[])?;
    if !cart.call("getId", &[])?.is_null() {
        cart = this
            .call("getOrderRepository", &[])?
            .call("findCartById", &[&cart.call("getId", &[])?])?;
    }
    this.call("getEventDispatcher", &[])?.call(
        "dispatch",
        &[
            &construct(r"Symfony\Component\EventDispatcher\GenericEvent", &[&cart])?,
            &Value::from("sylius.cart_summary"),
        ],
    )?;
    let event = this
        .get("eventDispatcher")?
        .call("dispatch", &[&Value::from("show"), &configuration, &cart])?;
    let event_response = event.call("getResponse", &[])?;
    if !event_response.is_null() {
        return Ok(event_response);
    }
    if !configuration.call("isHtmlRequest", &[])?.is_truthy() {
        return this.call("createRestView", &[&configuration, &cart]);
    }
    let form = this
        .get("resourceFormFactory")?
        .call("create", &[&configuration, &cart])?;
    this.call(
        "render",
        &[
            &configuration.call("getTemplate", &[&Value::from("summary.html")])?,
            &Value::from(
                php_array!["cart" => cart.clone(), "form" => form.call("createView", &[])?],
            ),
        ],
    )
}

/// `saveAction()`.
#[expect(clippy::too_many_lines, reason = "one method of PHP")]
fn save_action(this: &Value, args: &[Value]) -> Outcome {
    let request = &args[0];
    let configuration = this
        .get("requestConfigurationFactory")?
        .call("create", &[&this.get("metadata")?, request])?;
    this.call("isGrantedOr403", &[&configuration, &Value::from("update")])?;
    let mut resource = this.call("getCurrentCart", &[])?;
    let form = this
        .get("resourceFormFactory")?
        .call("create", &[&configuration, &resource])?;
    if php::in_array(&[
        &request.call("getMethod", &[])?,
        &Value::from(php_array!["POST", "PUT", "PATCH"]),
        &Value::from(true),
    ])?
    .is_truthy()
        && form
            .call("handleRequest", &[request])?
            .call("isSubmitted", &[])?
            .is_truthy()
        && form.call("isValid", &[])?.is_truthy()
    {
        resource = form.call("getData", &[])?;
        let event = this.get("eventDispatcher")?.call(
            "dispatchPreEvent",
            &[&Value::from("update"), &configuration, &resource],
        )?;
        if event.call("isStopped", &[])?.is_truthy()
            && !configuration.call("isHtmlRequest", &[])?.is_truthy()
        {
            return Err(php::exception(
                r"Symfony\Component\HttpKernel\Exception\HttpException",
                &[
                    &event.call("getErrorCode", &[])?,
                    &event.call("getMessage", &[])?,
                ],
            )?);
        }
        if event.call("isStopped", &[])?.is_truthy() {
            this.get("flashHelper")?
                .call("addFlashFromEvent", &[&configuration, &event])?;
            return this
                .get("redirectHandler")?
                .call("redirectToResource", &[&configuration, &resource]);
        }
        if configuration.call("hasStateMachine", &[])?.is_truthy() {
            this.get("stateMachine")?
                .call("apply", &[&configuration, &resource])?;
        }
        this.get("eventDispatcher")?.call(
            "dispatchPostEvent",
            &[&Value::from("update"), &configuration, &resource],
        )?;
        this.call("getEventDispatcher", &[])?.call(
            "dispatch",
            &[
                &construct(
                    r"Symfony\Component\EventDispatcher\GenericEvent",
                    &[&resource],
                )?,
                &Value::from("sylius.cart_change"),
            ],
        )?;
        this.get("manager")?.call("flush", &[])?;
        this.call("getEventDispatcher", &[])?.call(
            "dispatch",
            &[
                &construct(
                    r"Symfony\Component\EventDispatcher\GenericEvent",
                    &[&resource],
                )?,
                &Value::from("sylius.cart_post_change"),
            ],
        )?;
        if !configuration.call("isHtmlRequest", &[])?.is_truthy() {
            return this.call(
                "createRestView",
                &[&configuration, &Value::Null, &Value::from(204)],
            );
        }
        this.get("flashHelper")?.call(
            "addSuccessFlash",
            &[&configuration, &Value::from("update"), &resource],
        )?;
        return this
            .get("redirectHandler")?
            .call("redirectToResource", &[&configuration, &resource]);
    }
    if form.call("isSubmitted", &[])?.is_truthy() && !form.call("isValid", &[])?.is_truthy() {
        this.call("getCartResetter", &[])?
            .call("resetChanges", &[&resource])?;
        this.call(
            "addFlash",
            &[
                &Value::from("error"),
                &Value::from("sylius.cart.not_recalculated"),
            ],
        )?;
    }
    if !configuration.call("isHtmlRequest", &[])?.is_truthy() {
        return this.call(
            "createRestView",
            &[&configuration, &form, &Value::from(400)],
        );
    }
    this.call("render", &[&configuration.call("getTemplate", &[&php::concat(&[&Value::from("update"), &Value::from(".html")])?])?, &Value::from(php_array!["configuration" => configuration.clone(), php::key(&this.get("metadata")?.call("getName", &[])?)? => resource.clone(), "form" => form.call("createView", &[])?, "cart" => resource.clone()])])
}

/// `getCurrentCart()`.
fn get_current_cart(this: &Value, _: &[Value]) -> Outcome {
    this.call("getContext", &[])?.call("getCart", &[])
}

/// `getContext()`.
fn get_context(this: &Value, _: &[Value]) -> Outcome {
    this.call("get", &[&Value::from("sylius.context.cart")])
}

/// `getOrderRepository()`.
fn get_order_repository(this: &Value, _: &[Value]) -> Outcome {
    this.call("get", &[&Value::from("sylius.repository.order")])
}

/// `getCartResetter()`.
fn get_cart_resetter(this: &Value, _: &[Value]) -> Outcome {
    this.call("get", &[&Value::from("sylius.resetter.cart_changes")])
}

/// `getEventDispatcher()`.
fn get_event_dispatcher(this: &Value, _: &[Value]) -> Outcome {
    this.get("container")?
        .call("get", &[&Value::from("event_dispatcher")])
}
