//! `TokenValueBasedCartContext`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ApiBundle/Context/TokenValueBasedCartContext.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\ApiBundle\Context\TokenValueBasedCartContext";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Component\Order\Context\CartContextInterface"])
        .import(&[
            r"Sylius\Component\Core\Repository\OrderRepositoryInterface",
            r"Sylius\Component\Order\Model\OrderInterface",
            r"Symfony\Component\HttpFoundation\Request",
            r"Symfony\Component\HttpFoundation\RequestStack",
        ])
        .property("private RequestStack $requestStack")
        .property("private OrderRepositoryInterface $orderRepository")
        .property("private string $newApiRoute")
        .method(
            "__construct(\
                 RequestStack $requestStack, OrderRepositoryInterface $orderRepository, string \
                 $newApiRoute)",
            constructor,
        )
        .method("getCart(): OrderInterface", get_cart)
        .method("private getMainRequest(): Request", get_main_request)
        .method(
            "private checkApiRequest(Request $request): void",
            check_api_request,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("requestStack", args[0].clone())?;
    this.set("orderRepository", args[1].clone())?;
    this.set("newApiRoute", args[2].clone())?;
    Ok(Value::Null)
}

/// `getCart()`.
fn get_cart(this: &Value, _: &[Value]) -> Outcome {
    let request = this.call("getMainRequest", &[])?;
    this.call("checkApiRequest", &[&request])?;
    let token_value = request
        .get("attributes")?
        .call("get", &[&Value::from("tokenValue")])?;
    if token_value.is_null() {
        return Err(php::exception(
            r"Sylius\Component\Order\Context\CartNotFoundException",
            &[&Value::from(
                "Sylius was not able to find the cart, as there is no passed token value.",
            )],
        )?);
    }
    let cart = this
        .get("orderRepository")?
        .call("findCartByTokenValue", &[&token_value])?;
    if cart.is_null() {
        return Err(php::exception(
            r"Sylius\Component\Order\Context\CartNotFoundException",
            &[&Value::from(
                "Sylius was not able to find the cart for passed token value.",
            )],
        )?);
    }
    Ok(cart)
}

/// `getMainRequest()`.
fn get_main_request(this: &Value, _: &[Value]) -> Outcome {
    let main_request = this.get("requestStack")?.call("getMainRequest", &[])?;
    if main_request.is_null() {
        return Err(php::exception(
            r"Sylius\Component\Order\Context\CartNotFoundException",
            &[&Value::from("There is no main request on request stack.")],
        )?);
    }
    Ok(main_request)
}

/// `checkApiRequest()`.
fn check_api_request(this: &Value, args: &[Value]) -> Outcome {
    let request = &args[0];
    if !php::str_contains(&[
        &php::rawurldecode(&[&request.call("getPathInfo", &[])?])?,
        &this.get("newApiRoute")?,
    ])?
    .is_truthy()
    {
        return Err(php::exception(
            r"Sylius\Component\Order\Context\CartNotFoundException",
            &[&Value::from("The main request is not an API request.")],
        )?);
    }
    Ok(Value::Null)
}
