//! `RedirectTrait`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ShopBundle/Controller/RedirectTrait.php

use php_class::prelude::*;

/// Adds the members of the trait.
pub fn redirect(class: Class) -> Class {
    class.method(
        "private getRedirectUrl(\
             \\Symfony\\Component\\HttpFoundation\\Request $request, \
             ?\\Symfony\\Component\\Routing\\RouterInterface $router, \
             string $fallbackRoute = 'sylius_shop_homepage', \
             array $fallbackParameters = []): string",
        get_redirect_url,
    )
}

/// `getRedirectUrl()`.
fn get_redirect_url(_: &Value, args: &[Value]) -> Outcome {
    let [request, router, fallback_route, fallback_parameters] =
        [&args[0], &args[1], &args[2], &args[3]];
    let headers = request.get("headers")?;
    let referer = Value::from("referer");
    if router.is_null() {
        let host = request.call("getSchemeAndHttpHost", &[])?;
        return headers.call("get", &[&referer, &host]);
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
    let referer = headers.call("get", &[&referer])?;
    if !referer.is_null() {
        let same_page = same_page(router, &referer, fallback_parameters);
        match same_page {
            Err(thrown) if php::is_thrown(&thrown, &["Exception"]) => {}
            result => return result,
        }
    }
    router.call("generate", &[fallback_route, fallback_parameters])
}

/// The address of the route of the page `referer`, with other parameters.
fn same_page(router: &Value, referer: &Value, parameters: &Value) -> Outcome {
    let mut found = router.call("match", &[&php::url_path(&[referer])?])?;
    let route = found.item(&Value::from("_route"))?;
    php::unset(&mut found, &Value::from("_route"))?;
    php::unset(&mut found, &Value::from("_controller"))?;
    let parameters = php::array_merge(&[&found, parameters])?;
    router.call("generate", &[&route, &parameters])
}
