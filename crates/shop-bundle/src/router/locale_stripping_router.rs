//! `LocaleStrippingRouter`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ShopBundle/Router/LocaleStrippingRouter.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\ShopBundle\Router\LocaleStrippingRouter";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[
            r"Symfony\Component\Routing\RouterInterface",
            r"Symfony\Component\Routing\Matcher\RequestMatcherInterface",
            r"Symfony\Component\HttpKernel\CacheWarmer\WarmableInterface",
            r"Symfony\Component\Routing\RequestContextAwareInterface",
            r"Symfony\Component\Routing\Generator\UrlGeneratorInterface",
            r"Symfony\Component\Routing\Matcher\UrlMatcherInterface",
        ])
        .import(&[
            r"Sylius\Component\Locale\Context\LocaleContextInterface",
            r"Symfony\Component\HttpFoundation\Request",
            r"Symfony\Component\Routing\RequestContext",
            r"Symfony\Component\Routing\RouteCollection",
            r"Symfony\Component\Routing\RouterInterface",
        ])
        .property("private RouterInterface $router")
        .property("private LocaleContextInterface $localeContext")
        .method(
            "__construct(RouterInterface $router, LocaleContextInterface $localeContext)",
            constructor,
        )
        .method("match(string $pathinfo): array", match_)
        .method("matchRequest(Request $request): array", match_request)
        .method(
            "generate(string $name, array $parameters = [], int $referenceType = 1): string",
            generate,
        )
        .method("setContext(RequestContext $context): void", set_context)
        .method("getContext(): RequestContext", get_context)
        .method(
            "getRouteCollection(): RouteCollection",
            get_route_collection,
        )
        .method(
            "warmUp(string $cacheDir, ?string $buildDir = null): array",
            warm_up,
        )
        .method(
            "private removeUnusedQueryArgument(string $url, string $key, string $value): string",
            remove_unused_query_argument,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("router", args[0].clone())?;
    this.set("localeContext", args[1].clone())?;
    Ok(Value::Null)
}

/// `match()`.
fn match_(this: &Value, args: &[Value]) -> Outcome {
    let pathinfo = &args[0];
    this.get("router")?.call("match", &[pathinfo])
}

/// `matchRequest()`.
fn match_request(this: &Value, args: &[Value]) -> Outcome {
    let request = &args[0];
    if this
        .get("router")?
        .is_a(r"Symfony\Component\Routing\Matcher\RequestMatcherInterface")
    {
        return this.get("router")?.call("matchRequest", &[request]);
    }
    this.call("match", &[&request.call("getPathInfo", &[])?])
}

/// `generate()`.
fn generate(this: &Value, args: &[Value]) -> Outcome {
    let name = &args[0];
    let parameters = &args[1];
    let reference_type = &args[2];
    let url = this
        .get("router")?
        .call("generate", &[name, parameters, reference_type])?;
    if !php::str_contains(&[&url, &Value::from("_locale")])?.is_truthy() {
        return Ok(url);
    }
    this.call(
        "removeUnusedQueryArgument",
        &[
            &url,
            &Value::from("_locale"),
            &this.get("localeContext")?.call("getLocaleCode", &[])?,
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

/// `getRouteCollection()`.
fn get_route_collection(this: &Value, _: &[Value]) -> Outcome {
    this.get("router")?.call("getRouteCollection", &[])
}

/// `warmUp()`.
fn warm_up(this: &Value, args: &[Value]) -> Outcome {
    let cache_dir = &args[0];
    let build_dir = &args[1];
    if this
        .get("router")?
        .is_a(r"Symfony\Component\HttpKernel\CacheWarmer\WarmableInterface")
    {
        return this.get("router")?.call("warmUp", &[cache_dir, build_dir]);
    }
    Ok(Value::from(PhpArray::new()))
}

/// `removeUnusedQueryArgument()`.
fn remove_unused_query_argument(_: &Value, args: &[Value]) -> Outcome {
    let url = &args[0];
    let key = &args[1];
    let value = &args[2];
    let replace = Value::from(
        php_array![php::key(&php::sprintf(&[&Value::from("&%s=%s"), key, value])?)? => "", php::key(&php::sprintf(&[&Value::from("?%s=%s&"), key, value])?)? => "?", php::key(&php::sprintf(&[&Value::from("?%s=%s"), key, value])?)? => ""],
    );
    php::str_replace(&[&php::array_keys(&[&replace])?, &replace, url])
}
