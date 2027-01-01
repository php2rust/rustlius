//! `RequestAwarePositionRouteGeneratorFactory`.
//!
//! Upstream: babdev/pagerfanta-bundle/src/RouteGenerator/RequestAwarePositionRouteGeneratorFactory.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str =
    r"BabDev\PagerfantaBundle\RouteGenerator\RequestAwarePositionRouteGeneratorFactory";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS).implements(&[r"Pagerfanta\RouteGenerator\PositionRouteGeneratorFactoryInterface"]).uses(crate::route_generator::resolves_route_generator_options::resolves_route_generator_options)
.import(&[r"Pagerfanta\Cursor\CursorEncoderInterface", r"Pagerfanta\RouteGenerator\PositionRouteGeneratorInterface", r"Symfony\Component\HttpFoundation\RequestStack", r"Symfony\Component\PropertyAccess\PropertyAccessorInterface", r"Symfony\Component\Routing\Generator\UrlGeneratorInterface"])
.property("private readonly UrlGeneratorInterface $router")
.property("private readonly RequestStack $requestStack")
.property("private readonly PropertyAccessorInterface $propertyAccessor")
.property("private readonly ?CursorEncoderInterface $cursorEncoder")
.method("__construct(\
                 UrlGeneratorInterface $router, RequestStack $requestStack, \
                 PropertyAccessorInterface $propertyAccessor, ?CursorEncoderInterface \
                 $cursorEncoder = null)", constructor)
.method("createPositionRouteGenerator(array $options = []): PositionRouteGeneratorInterface", create_position_route_generator)
.register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("router", args[0].clone())?;
    this.set("requestStack", args[1].clone())?;
    this.set("propertyAccessor", args[2].clone())?;
    this.set("cursorEncoder", args[3].clone())?;
    Ok(Value::Null)
}

/// `createPositionRouteGenerator()`.
fn create_position_route_generator(this: &Value, args: &[Value]) -> Outcome {
    let options = &args[0];
    construct(
        r"BabDev\PagerfantaBundle\RouteGenerator\RouterAwarePositionRouteGenerator",
        &[
            &this.get("router")?,
            &this.get("propertyAccessor")?,
            &this.get("cursorEncoder")?,
            &this.call("resolveOptions", &[options])?,
        ],
    )
}
