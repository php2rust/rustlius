//! `RedirectPathExtension`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/UiBundle/Twig/RedirectPathExtension.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\UiBundle\Twig\RedirectPathExtension";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Twig\Extension\AbstractExtension")
        .import(&[
            r"Sylius\Bundle\GridBundle\Storage\FilterStorageInterface",
            r"Symfony\Component\Routing\RouterInterface",
        ])
        .property("private FilterStorageInterface $filterStorage")
        .property("private RouterInterface $router")
        .method(
            "__construct(FilterStorageInterface $filterStorage, RouterInterface $router)",
            constructor,
        )
        .method("getFunctions(): array", get_functions)
        .method(
            "generateRedirectPath(?string $path): ?string",
            generate_redirect_path,
        )
        .method(
            "private hasAdditionalParameters(array $routeInfo): bool",
            has_additional_parameters,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("filterStorage", args[0].clone())?;
    this.set("router", args[1].clone())?;
    Ok(Value::Null)
}

/// `getFunctions()`.
fn get_functions(this: &Value, _: &[Value]) -> Outcome {
    Ok(Value::from(php_array![construct(
        r"Twig\TwigFunction",
        &[
            &Value::from("sylius_generate_redirect_path"),
            &Value::from(php_array![this.clone(), "generateRedirectPath"])
        ]
    )?]))
}

/// `generateRedirectPath()`.
fn generate_redirect_path(this: &Value, args: &[Value]) -> Outcome {
    let path = &args[0];
    let mut route_info = Value::Null;
    if path.is_null() {
        return Ok(Value::Null);
    }
    let request = call_static(
        r"Symfony\Component\HttpFoundation\Request",
        "create",
        &[path],
    )?;
    match php::attempt(|| {
        route_info = this
            .get("router")?
            .call("match", &[&request.call("getPathInfo", &[])?])?;
        Ok(())
    }) {
        Ok(()) => {}
        Err(thrown) if php::is_thrown(&thrown, &["Throwable"]) => {
            return Ok(path.clone());
        }
        Err(thrown) => return Err(thrown),
    }
    if !same(
        &Value::from(PhpArray::new()),
        &request.get("query")?.call("all", &[])?,
    ) || this
        .call("hasAdditionalParameters", &[&route_info])?
        .is_truthy()
    {
        return Ok(path.clone());
    }
    let route = route_info.item(&Value::from("_route"))?;
    this.get("router")?.call(
        "generate",
        &[&route, &this.get("filterStorage")?.call("all", &[])?],
    )
}

/// `hasAdditionalParameters()`.
fn has_additional_parameters(_: &Value, args: &[Value]) -> Outcome {
    let route_info = &args[0];
    Ok(Value::from(ops::less(
        &Value::from(3),
        &php::count(&[route_info])?,
    )))
}
