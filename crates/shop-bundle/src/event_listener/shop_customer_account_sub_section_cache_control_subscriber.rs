//! `ShopCustomerAccountSubSectionCacheControlSubscriber`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ShopBundle/EventListener/ShopCustomerAccountSubSectionCacheControlSubscriber.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str =
    r"Sylius\Bundle\ShopBundle\EventListener\ShopCustomerAccountSubSectionCacheControlSubscriber";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Symfony\Component\EventDispatcher\EventSubscriberInterface"])
        .import(&[
            r"Sylius\Bundle\CoreBundle\SectionResolver\SectionProviderInterface",
            r"Symfony\Component\HttpKernel\Event\ResponseEvent",
        ])
        .property("private $sectionProvider")
        .setter(
            "__construct(SectionProviderInterface $sectionProvider)",
            "sectionProvider",
        )
        .method("static getSubscribedEvents(): array", get_subscribed_events)
        .method(
            "setCacheControlDirectives(ResponseEvent $event): void",
            set_cache_control_directives,
        )
        .register();
}

/// `getSubscribedEvents()`.
fn get_subscribed_events(_: &Value, _: &[Value]) -> Outcome {
    Ok(Value::from(
        php_array!["kernel.response" => "setCacheControlDirectives"],
    ))
}

/// `setCacheControlDirectives()`.
fn set_cache_control_directives(this: &Value, args: &[Value]) -> Outcome {
    let event = &args[0];
    if !this
        .get("sectionProvider")?
        .call("getSection", &[])?
        .is_a(r"Sylius\Bundle\ShopBundle\SectionResolver\ShopCustomerAccountSubSection")
    {
        return Ok(Value::Null);
    }
    let response = event.call("getResponse", &[])?;
    response.get("headers")?.call(
        "addCacheControlDirective",
        &[&Value::from("no-cache"), &Value::from(true)],
    )?;
    response.get("headers")?.call(
        "addCacheControlDirective",
        &[&Value::from("max-age"), &Value::from("0")],
    )?;
    response.get("headers")?.call(
        "addCacheControlDirective",
        &[&Value::from("must-revalidate"), &Value::from(true)],
    )?;
    response.get("headers")?.call(
        "addCacheControlDirective",
        &[&Value::from("no-store"), &Value::from(true)],
    )?;
    Ok(Value::Null)
}
