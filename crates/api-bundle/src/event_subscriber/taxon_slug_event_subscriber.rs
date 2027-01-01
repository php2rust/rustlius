//! `TaxonSlugEventSubscriber`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ApiBundle/EventSubscriber/TaxonSlugEventSubscriber.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\ApiBundle\EventSubscriber\TaxonSlugEventSubscriber";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Symfony\Component\EventDispatcher\EventSubscriberInterface"])
        .import(&[
            r"Sylius\Component\Taxonomy\Generator\TaxonSlugGeneratorInterface",
            r"Symfony\Component\HttpKernel\Event\ViewEvent",
        ])
        .property("private TaxonSlugGeneratorInterface $taxonSlugGenerator")
        .method(
            "__construct(TaxonSlugGeneratorInterface $taxonSlugGenerator)",
            constructor,
        )
        .method("static getSubscribedEvents(): array", get_subscribed_events)
        .method("generateSlug(ViewEvent $event): void", generate_slug)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("taxonSlugGenerator", args[0].clone())?;
    Ok(Value::Null)
}

/// `getSubscribedEvents()`.
fn get_subscribed_events(_: &Value, _: &[Value]) -> Outcome {
    Ok(Value::from(
        php_array!["kernel.view" => Value::from(php_array!["generateSlug", 65])],
    ))
}

/// `generateSlug()`.
fn generate_slug(this: &Value, args: &[Value]) -> Outcome {
    let event = &args[0];
    let taxon = event.call("getControllerResult", &[])?;
    let method = event.call("getRequest", &[])?.call("getMethod", &[])?;
    if !taxon.is_a(r"Sylius\Component\Core\Model\TaxonInterface")
        || !php::in_array(&[
            &method,
            &Value::from(php_array!["POST", "PUT"]),
            &Value::from(true),
        ])?
        .is_truthy()
    {
        return Ok(Value::Null);
    }
    for (_, translation) in taxon.call("getTranslations", &[])?.pairs()? {
        if !translation.call("getSlug", &[])?.is_null()
            && !same(&translation.call("getSlug", &[])?, &Value::from(""))
        {
            continue;
        }
        if translation.call("getName", &[])?.is_null()
            || same(&translation.call("getName", &[])?, &Value::from(""))
        {
            continue;
        }
        translation.call(
            "setSlug",
            &[&this
                .get("taxonSlugGenerator")?
                .call("generate", &[&taxon, &translation.call("getLocale", &[])?])?],
        )?;
    }
    event.call("setControllerResult", &[&taxon])?;
    Ok(Value::Null)
}
