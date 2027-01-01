//! `CheckoutStateUrlGenerator`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/Checkout/CheckoutStateUrlGenerator.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\CoreBundle\Checkout\CheckoutStateUrlGenerator";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[
            r"Sylius\Bundle\CoreBundle\Checkout\CheckoutStateUrlGeneratorInterface",
            r"Symfony\Component\Routing\RequestContextAwareInterface",
            r"Symfony\Component\Routing\Generator\UrlGeneratorInterface",
        ])
        .import(&[
            r"Sylius\Component\Core\Model\OrderInterface",
            r"Symfony\Component\Routing\RequestContext",
            r"Symfony\Component\Routing\RouterInterface",
        ])
        .property("private RouterInterface $router")
        .property("private array $routeCollection")
        .method(
            "__construct(RouterInterface $router, array $routeCollection)",
            constructor,
        )
        .method(
            "generate(string $name, array $parameters = [], int $referenceType = 1): string",
            generate,
        )
        .method(
            "generateForOrderCheckoutState(\
                 OrderInterface $order, array $parameters = [], int $referenceType = 1): \
                 string",
            generate_for_order_checkout_state,
        )
        .method(
            "generateForCart(array $parameters = [], int $referenceType = 1): string",
            generate_for_cart,
        )
        .method("setContext(RequestContext $context): void", set_context)
        .method("getContext(): RequestContext", get_context)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("router", args[0].clone())?;
    this.set("routeCollection", args[1].clone())?;
    Ok(Value::Null)
}

/// `generate()`.
fn generate(this: &Value, args: &[Value]) -> Outcome {
    let name = &args[0];
    let parameters = &args[1];
    let reference_type = &args[2];
    this.get("router")?
        .call("generate", &[name, parameters, reference_type])
}

/// `generateForOrderCheckoutState()`.
fn generate_for_order_checkout_state(this: &Value, args: &[Value]) -> Outcome {
    let order = &args[0];
    let parameters = &args[1];
    let reference_type = &args[2];
    if !this
        .get("routeCollection")?
        .item(&order.call("getCheckoutState", &[])?)?
        .has_item(&Value::from("route"))?
    {
        return Err(php::exception(
            r"Symfony\Component\Routing\Exception\RouteNotFoundException",
            &[],
        )?);
    }
    this.get("router")?.call(
        "generate",
        &[
            &this
                .get("routeCollection")?
                .item(&order.call("getCheckoutState", &[])?)?
                .item(&Value::from("route"))?,
            parameters,
            reference_type,
        ],
    )
}

/// `generateForCart()`.
fn generate_for_cart(this: &Value, args: &[Value]) -> Outcome {
    let parameters = &args[0];
    let reference_type = &args[1];
    if !this
        .get("routeCollection")?
        .item(&Value::from("empty_order"))?
        .has_item(&Value::from("route"))?
    {
        return Err(php::exception(
            r"Symfony\Component\Routing\Exception\RouteNotFoundException",
            &[],
        )?);
    }
    this.get("router")?.call(
        "generate",
        &[
            &this
                .get("routeCollection")?
                .item(&Value::from("empty_order"))?
                .item(&Value::from("route"))?,
            parameters,
            reference_type,
        ],
    )
}

/// `setContext()`.
fn set_context(this: &Value, args: &[Value]) -> Outcome {
    let context = &args[0];
    this.get("router")?.call("setContext", &[context])?;
    Ok(Value::Null)
}

/// `getContext()`.
fn get_context(this: &Value, _: &[Value]) -> Outcome {
    this.get("router")?.call("getContext", &[])
}
