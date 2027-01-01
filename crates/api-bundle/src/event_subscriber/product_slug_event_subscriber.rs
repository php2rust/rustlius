//! `ProductSlugEventSubscriber`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ApiBundle/EventSubscriber/ProductSlugEventSubscriber.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\ApiBundle\EventSubscriber\ProductSlugEventSubscriber";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Symfony\Component\EventDispatcher\EventSubscriberInterface"])
        .import(&[
            r"Sylius\Component\Product\Generator\SlugGeneratorInterface",
            r"Symfony\Component\HttpKernel\Event\ViewEvent",
        ])
        .property("private SlugGeneratorInterface $slugGenerator")
        .method(
            "__construct(SlugGeneratorInterface $slugGenerator)",
            constructor,
        )
        .method("static getSubscribedEvents(): array", get_subscribed_events)
        .method("generateSlug(ViewEvent $event): void", generate_slug)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("slugGenerator", args[0].clone())?;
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
    let product = event.call("getControllerResult", &[])?;
    let method = event.call("getRequest", &[])?.call("getMethod", &[])?;
    if !product.is_a(r"Sylius\Component\Core\Model\ProductInterface")
        || !php::in_array(&[
            &method,
            &Value::from(php_array!["POST", "PUT"]),
            &Value::from(true),
        ])?
        .is_truthy()
    {
        return Ok(Value::Null);
    }
    for (_, product_translation) in product.call("getTranslations", &[])?.pairs()? {
        if !product_translation.call("getSlug", &[])?.is_null()
            && !same(&product_translation.call("getSlug", &[])?, &Value::from(""))
        {
            continue;
        }
        if product_translation.call("getName", &[])?.is_null()
            || same(&product_translation.call("getName", &[])?, &Value::from(""))
        {
            continue;
        }
        product_translation.call(
            "setSlug",
            &[&this
                .get("slugGenerator")?
                .call("generate", &[&product_translation.call("getName", &[])?])?],
        )?;
    }
    event.call("setControllerResult", &[&product])?;
    Ok(Value::Null)
}
