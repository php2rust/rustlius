//! `RedirectTrait`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ShopBundle/Controller/RedirectTrait.php

use php_class::prelude::*;

/// Adds the members of the trait.
pub fn redirect(class: Class) -> Class {
    class.method(
        "private getRedirectUrl(\
                 \\Symfony\\Component\\HttpFoundation\\Request $request, \
                 ?\\Symfony\\Component\\Routing\\RouterInterface $router, string $fallbackRoute \
                 = 'sylius_shop_homepage', array $fallbackParameters = []): string",
        get_redirect_url,
    )
}

/// `getRedirectUrl()`.
fn get_redirect_url(_: &Value, args: &[Value]) -> Outcome {
    let request = &args[0];
    let router = &args[1];
    let fallback_route = &args[2];
    let fallback_parameters = &args[3];
    if router.is_null() {
        return request.get("headers")?.call(
            "get",
            &[
                &Value::from("referer"),
                &request.call("getSchemeAndHttpHost", &[])?,
            ],
        );
    }
    let redirect = request
        .get("attributes")?
        .call(
            "get",
            &[&Value::from("_sylius"), &Value::from(PhpArray::new())],
        )?
        .item(&Value::from("redirect"))?;
    if !redirect.is_null() {
        return router.call("generate", &[&redirect]);
    }
    let referer = request
        .get("headers")?
        .call("get", &[&Value::from("referer")])?;
    if !referer.is_null() {
        match php::attempt(|| {
            let mut match_ =
                router.call("match", &[&php::parse_url(&[&referer, &Value::from(5)])?])?;
            let route = match_.item(&Value::from("_route"))?;
            php::unset(&mut match_, &Value::from("_route"))?;
            php::unset(&mut match_, &Value::from("_controller"))?;
            router.call(
                "generate",
                &[&route, &php::array_merge(&[&match_, fallback_parameters])?],
            )
        }) {
            Ok(value) => return Ok(value),
            Err(thrown) if php::is_thrown(&thrown, &["Exception"]) => {}
            Err(thrown) => return Err(thrown),
        }
    }
    router.call("generate", &[fallback_route, fallback_parameters])
}
