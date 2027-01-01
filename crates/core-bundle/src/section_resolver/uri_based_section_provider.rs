//! `UriBasedSectionProvider`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/SectionResolver/UriBasedSectionProvider.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\CoreBundle\SectionResolver\UriBasedSectionProvider";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Bundle\CoreBundle\SectionResolver\SectionProviderInterface"])
        .import(&[r"Symfony\Component\HttpFoundation\RequestStack"])
        .property("private iterable $resolvers")
        .property("private RequestStack $requestStack")
        .method(
            "__construct(RequestStack $requestStack, iterable $resolvers)",
            constructor,
        )
        .method("getSection(): ?SectionInterface", get_section)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("requestStack", args[0].clone())?;
    let resolvers = &args[1];
    assert::all_is_instance_of(&[
        resolvers,
        &Value::from(r"Sylius\Bundle\CoreBundle\SectionResolver\UriBasedSectionResolverInterface"),
    ])?;
    this.set("resolvers", resolvers.clone())?;
    Ok(Value::Null)
}

/// `getSection()`.
fn get_section(this: &Value, _: &[Value]) -> Outcome {
    let request = this.get("requestStack")?.call("getMainRequest", &[])?;
    if request.is_null() {
        return Ok(Value::Null);
    }
    let uri = php::rawurldecode(&[&request.call("getPathInfo", &[])?])?;
    for (_, resolver) in this.get("resolvers")?.pairs()? {
        match php::attempt(|| resolver.call("getSection", &[&uri])) {
            Ok(value) => return Ok(value),
            Err(thrown)
                if php::is_thrown(
                    &thrown,
                    &[r"Sylius\Bundle\CoreBundle\SectionResolver\SectionCannotBeResolvedException"],
                ) => {}
            Err(thrown) => return Err(thrown),
        }
    }
    Ok(Value::Null)
}
