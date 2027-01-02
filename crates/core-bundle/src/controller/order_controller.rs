//! `OrderController`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/Controller/OrderController.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\CoreBundle\Controller\OrderController";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Sylius\Bundle\OrderBundle\Controller\OrderController")
        .import(&[
            r"Symfony\Component\HttpFoundation\Request",
            r"Symfony\Component\HttpFoundation\Response",
        ])
        .method("summaryAction(Request $request): Response", summary_action)
        .method(
            "thankYouAction(Request $request): Response",
            thank_you_action,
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
        let order_repository = this.call("getOrderRepository", &[])?;
        assert::is_instance_of(&[
            &order_repository,
            &Value::from(r"Sylius\Component\Core\Repository\OrderRepositoryInterface"),
        ])?;
        cart = order_repository.call("findCartForSummary", &[&cart.call("getId", &[])?])?;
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

/// `thankYouAction()`.
fn thank_you_action(this: &Value, args: &[Value]) -> Outcome {
    let request = &args[0];
    let configuration = this
        .get("requestConfigurationFactory")?
        .call("create", &[&this.get("metadata")?, request])?;
    let order_id = request
        .call("getSession", &[])?
        .call("get", &[&Value::from("sylius_order_id"), &Value::Null])?;
    if order_id.is_null() {
        let options = configuration
            .call("getParameters", &[])?
            .call("get", &[&Value::from("after_failure")])?;
        return this.get("redirectHandler")?.call(
            "redirectToRoute",
            &[
                &configuration,
                &match options.item(&Value::from("route"))? {
                    Value::Null => "sylius_shop_homepage".into(),
                    value => value,
                },
                &match options.item(&Value::from("parameters"))? {
                    Value::Null => Value::from(PhpArray::new()),
                    value => value,
                },
            ],
        );
    }
    request
        .call("getSession", &[])?
        .call("remove", &[&Value::from("sylius_order_id")])?;
    let order = this.get("repository")?.call("find", &[&order_id])?;
    assert::not_null(&[&order])?;
    this.call(
        "render",
        &[
            &configuration
                .call("getParameters", &[])?
                .call("get", &[&Value::from("template")])?,
            &Value::from(php_array!["order" => order.clone()]),
        ],
    )
}
