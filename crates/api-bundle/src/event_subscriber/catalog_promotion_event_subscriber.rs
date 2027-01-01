//! `CatalogPromotionEventSubscriber`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ApiBundle/EventSubscriber/CatalogPromotionEventSubscriber.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\ApiBundle\EventSubscriber\CatalogPromotionEventSubscriber";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS).implements(&[r"Symfony\Component\EventDispatcher\EventSubscriberInterface"])
.import(&[r"Sylius\Bundle\CoreBundle\CatalogPromotion\Announcer\CatalogPromotionAnnouncerInterface", r"Symfony\Component\HttpKernel\Event\ViewEvent"])
.property("private CatalogPromotionAnnouncerInterface $catalogPromotionAnnouncer")
.method("__construct(CatalogPromotionAnnouncerInterface $catalogPromotionAnnouncer)", constructor)
.method("static getSubscribedEvents(): array", get_subscribed_events)
.method("postWrite(ViewEvent $event): void", post_write)
.register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("catalogPromotionAnnouncer", args[0].clone())?;
    Ok(Value::Null)
}

/// `getSubscribedEvents()`.
fn get_subscribed_events(_: &Value, _: &[Value]) -> Outcome {
    Ok(Value::from(
        php_array!["kernel.view" => Value::from(php_array!["postWrite", 31])],
    ))
}

/// `postWrite()`.
fn post_write(this: &Value, args: &[Value]) -> Outcome {
    let event = &args[0];
    let catalog_promotion = event.call("getControllerResult", &[])?;
    if !catalog_promotion.is_a(r"Sylius\Component\Core\Model\CatalogPromotionInterface") {
        return Ok(Value::Null);
    }
    let method = event.call("getRequest", &[])?.call("getMethod", &[])?;
    if same(&method, &Value::from("POST")) {
        this.get("catalogPromotionAnnouncer")?.call(
            "dispatchCatalogPromotionCreatedEvent",
            &[&catalog_promotion],
        )?;
        return Ok(Value::Null);
    }
    if php::in_array(&[
        &method,
        &Value::from(php_array!["PUT", "PATCH"]),
        &Value::from(true),
    ])?
    .is_truthy()
    {
        this.get("catalogPromotionAnnouncer")?.call(
            "dispatchCatalogPromotionUpdatedEvent",
            &[&catalog_promotion],
        )?;
    }
    Ok(Value::Null)
}
