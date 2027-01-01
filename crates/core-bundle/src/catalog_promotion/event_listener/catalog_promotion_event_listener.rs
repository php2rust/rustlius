//! `CatalogPromotionEventListener`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/CatalogPromotion/EventListener/CatalogPromotionEventListener.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str =
    r"Sylius\Bundle\CoreBundle\CatalogPromotion\EventListener\CatalogPromotionEventListener";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
.import(&[r"Sylius\Bundle\CoreBundle\CatalogPromotion\Announcer\CatalogPromotionAnnouncerInterface", r"Symfony\Component\EventDispatcher\GenericEvent"])
.property("private CatalogPromotionAnnouncerInterface $catalogPromotionAnnouncer")
.method("__construct(CatalogPromotionAnnouncerInterface $catalogPromotionAnnouncer)", constructor)
.method("handleCatalogPromotionCreatedEvent(GenericEvent $event): void", handle_catalog_promotion_created_event)
.method("handleCatalogPromotionUpdatedEvent(GenericEvent $event): void", handle_catalog_promotion_updated_event)
.register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("catalogPromotionAnnouncer", args[0].clone())?;
    Ok(Value::Null)
}

/// `handleCatalogPromotionCreatedEvent()`.
fn handle_catalog_promotion_created_event(this: &Value, args: &[Value]) -> Outcome {
    let event = &args[0];
    let catalog_promotion = event.call("getSubject", &[])?;
    assert::is_instance_of(&[
        &catalog_promotion,
        &Value::from(r"Sylius\Component\Core\Model\CatalogPromotionInterface"),
    ])?;
    this.get("catalogPromotionAnnouncer")?.call(
        "dispatchCatalogPromotionCreatedEvent",
        &[&catalog_promotion],
    )?;
    Ok(Value::Null)
}

/// `handleCatalogPromotionUpdatedEvent()`.
fn handle_catalog_promotion_updated_event(this: &Value, args: &[Value]) -> Outcome {
    let event = &args[0];
    let catalog_promotion = event.call("getSubject", &[])?;
    assert::is_instance_of(&[
        &catalog_promotion,
        &Value::from(r"Sylius\Component\Core\Model\CatalogPromotionInterface"),
    ])?;
    this.get("catalogPromotionAnnouncer")?.call(
        "dispatchCatalogPromotionUpdatedEvent",
        &[&catalog_promotion],
    )?;
    Ok(Value::Null)
}
