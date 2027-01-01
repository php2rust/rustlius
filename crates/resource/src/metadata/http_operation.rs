//! `HttpOperation`.
//!
//! Upstream: sylius/resource-bundle/src/Component/src/Metadata/HttpOperation.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Resource\Metadata\HttpOperation";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Sylius\Resource\Metadata\Operation")
        .import(&["Stringable"])
        .property("protected $twigContextFactory")
        .property("protected ?array $methods")
        .property("protected ?string $path")
        .property("protected ?string $routeName")
        .property("protected ?string $routePrefix")
        .property("protected ?array $routeRequirements")
        .property("protected ?string $routeCondition")
        .property("protected ?string $redirectTo")
        .property("protected ?string $redirectToRoute")
        .property("protected ?array $redirectArguments")
        .property("protected ?array $vars")
        .method(
            "__construct(\
                 ?array $methods = null, ?string $path = null, ?string $routeName = null, \
                 ?string $routePrefix = null, ?array $routeRequirements = null, ?string \
                 $routeCondition = null, ?string $template = null, ?string $shortName = null, \
                 ?string $name = null, string|callable|null $provider = null, \
                 string|callable|null $processor = null, string|callable|null $responder = \
                 null, string|callable|null $repository = null, ?string $repositoryMethod = \
                 null, ?array $repositoryArguments = null, ?bool $read = null, ?bool $write = \
                 null, ?bool $validate = null, ?bool $deserialize = null, ?bool $serialize = \
                 null, ?string $formType = null, ?array $formOptions = null, ?array \
                 $normalizationContext = null, ?array $denormalizationContext = null, ?array \
                 $validationContext = null, ?string $eventShortName = null, ?string \
                 $notificationMessage = null, string|Stringable|null $security = null, ?string \
                 $securityMessage = null, string|callable|null $twigContextFactory = null, \
                 ?string $redirectTo = null, ?string $redirectToRoute = null, ?array \
                 $redirectArguments = null, ?array $vars = null)",
            constructor,
        )
        .getter("getMethods(): ?array", "methods")
        .method("withMethods(array $methods): self", with_methods)
        .getter("getPath(): ?string", "path")
        .method("withPath(string $path): self", with_path)
        .getter("getRouteName(): ?string", "routeName")
        .method("withRouteName(string $routeName): self", with_route_name)
        .getter("getRoutePrefix(): ?string", "routePrefix")
        .method(
            "withRoutePrefix(?string $routePrefix): self",
            with_route_prefix,
        )
        .getter("getRouteRequirements(): ?array", "routeRequirements")
        .method(
            "withRouteRequirements(array $routeRequirements): self",
            with_route_requirements,
        )
        .getter("getRouteCondition(): ?string", "routeCondition")
        .method(
            "withRouteCondition(?string $routeCondition): self",
            with_route_condition,
        )
        .getter(
            "getTwigContextFactory(): callable|string|null",
            "twigContextFactory",
        )
        .method(
            "withTwigContextFactory(callable|string|null $twigContextFactory): self",
            with_twig_context_factory,
        )
        .getter("getRedirectTo(): ?string", "redirectTo")
        .method(
            "withRedirectTo(?string $redirectTo): self",
            with_redirect_to,
        )
        .getter("getRedirectToRoute(): ?string", "redirectToRoute")
        .method(
            "withRedirectToRoute(string $redirectToRoute): self",
            with_redirect_to_route,
        )
        .getter("getRedirectArguments(): ?array", "redirectArguments")
        .method(
            "withRedirectArguments(array $redirectArguments): self",
            with_redirect_arguments,
        )
        .getter("getVars(): ?array", "vars")
        .method("withVars(array $vars): self", with_vars)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("methods", args[0].clone())?;
    this.set("path", args[1].clone())?;
    this.set("routeName", args[2].clone())?;
    this.set("routePrefix", args[3].clone())?;
    this.set("routeRequirements", args[4].clone())?;
    this.set("routeCondition", args[5].clone())?;
    this.set("redirectTo", args[30].clone())?;
    this.set("redirectToRoute", args[31].clone())?;
    this.set("redirectArguments", args[32].clone())?;
    this.set("vars", args[33].clone())?;
    let template = &args[6];
    let short_name = &args[7];
    let name = &args[8];
    let provider = &args[9];
    let processor = &args[10];
    let responder = &args[11];
    let repository = &args[12];
    let repository_method = &args[13];
    let repository_arguments = &args[14];
    let read = &args[15];
    let write = &args[16];
    let validate = &args[17];
    let deserialize = &args[18];
    let serialize = &args[19];
    let form_type = &args[20];
    let form_options = &args[21];
    let normalization_context = &args[22];
    let denormalization_context = &args[23];
    let validation_context = &args[24];
    let event_short_name = &args[25];
    let notification_message = &args[26];
    let security = &args[27];
    let security_message = &args[28];
    let twig_context_factory = &args[29];
    this.call_of(
        r"Sylius\Resource\Metadata\Operation",
        "__construct",
        &[
            template,
            short_name,
            name,
            provider,
            processor,
            responder,
            repository,
            repository_method,
            repository_arguments,
            read,
            write,
            validate,
            deserialize,
            serialize,
            form_type,
            form_options,
            normalization_context,
            denormalization_context,
            validation_context,
            event_short_name,
            notification_message,
            security,
            security_message,
        ],
    )?;
    this.set("twigContextFactory", twig_context_factory.clone())?;
    Ok(Value::Null)
}

/// `withMethods()`.
fn with_methods(this: &Value, args: &[Value]) -> Outcome {
    let methods = &args[0];
    let self_ = php::clone(this)?;
    self_.set("methods", methods.clone())?;
    Ok(self_)
}

/// `withPath()`.
fn with_path(this: &Value, args: &[Value]) -> Outcome {
    let path = &args[0];
    let self_ = php::clone(this)?;
    self_.set("path", path.clone())?;
    Ok(self_)
}

/// `withRouteName()`.
fn with_route_name(this: &Value, args: &[Value]) -> Outcome {
    let route_name = &args[0];
    let self_ = php::clone(this)?;
    self_.set("routeName", route_name.clone())?;
    Ok(self_)
}

/// `withRoutePrefix()`.
fn with_route_prefix(this: &Value, args: &[Value]) -> Outcome {
    let route_prefix = &args[0];
    let self_ = php::clone(this)?;
    self_.set("routePrefix", route_prefix.clone())?;
    Ok(self_)
}

/// `withRouteRequirements()`.
fn with_route_requirements(this: &Value, args: &[Value]) -> Outcome {
    let route_requirements = &args[0];
    let self_ = php::clone(this)?;
    self_.set("routeRequirements", route_requirements.clone())?;
    Ok(self_)
}

/// `withRouteCondition()`.
fn with_route_condition(this: &Value, args: &[Value]) -> Outcome {
    let route_condition = &args[0];
    let self_ = php::clone(this)?;
    self_.set("routeCondition", route_condition.clone())?;
    Ok(self_)
}

/// `withTwigContextFactory()`.
fn with_twig_context_factory(this: &Value, args: &[Value]) -> Outcome {
    let twig_context_factory = &args[0];
    let self_ = php::clone(this)?;
    self_.set("twigContextFactory", twig_context_factory.clone())?;
    Ok(self_)
}

/// `withRedirectTo()`.
fn with_redirect_to(this: &Value, args: &[Value]) -> Outcome {
    let redirect_to = &args[0];
    let self_ = php::clone(this)?;
    self_.set("redirectTo", redirect_to.clone())?;
    Ok(self_)
}

/// `withRedirectToRoute()`.
fn with_redirect_to_route(this: &Value, args: &[Value]) -> Outcome {
    let redirect_to_route = &args[0];
    let self_ = php::clone(this)?;
    self_.set("redirectToRoute", redirect_to_route.clone())?;
    Ok(self_)
}

/// `withRedirectArguments()`.
fn with_redirect_arguments(this: &Value, args: &[Value]) -> Outcome {
    let redirect_arguments = &args[0];
    let self_ = php::clone(this)?;
    self_.set("redirectArguments", redirect_arguments.clone())?;
    Ok(self_)
}

/// `withVars()`.
fn with_vars(this: &Value, args: &[Value]) -> Outcome {
    let vars = &args[0];
    let self_ = php::clone(this)?;
    self_.set("vars", vars.clone())?;
    Ok(self_)
}
