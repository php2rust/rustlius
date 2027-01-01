//! `CatalogPromotionRemovalAnnouncer`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/CatalogPromotion/Announcer/CatalogPromotionRemovalAnnouncer.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str =
    r"Sylius\Bundle\CoreBundle\CatalogPromotion\Announcer\CatalogPromotionRemovalAnnouncer";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS).implements(&[r"Sylius\Bundle\CoreBundle\CatalogPromotion\Announcer\CatalogPromotionRemovalAnnouncerInterface"])
.import(&[r"Sylius\Component\Core\Model\CatalogPromotionInterface", r"Symfony\Component\Messenger\MessageBusInterface"])
.property("private MessageBusInterface $commandBus")
.method("__construct(MessageBusInterface $commandBus)", constructor)
.method("dispatchCatalogPromotionRemoval(CatalogPromotionInterface $catalogPromotion): void", dispatch_catalog_promotion_removal)
.register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("commandBus", args[0].clone())?;
    Ok(Value::Null)
}

/// `dispatchCatalogPromotionRemoval()`.
fn dispatch_catalog_promotion_removal(this: &Value, args: &[Value]) -> Outcome {
    let catalog_promotion = &args[0];
    this.get("commandBus")?.call(
        "dispatch",
        &[&construct(
            r"Sylius\Bundle\CoreBundle\CatalogPromotion\Command\UpdateCatalogPromotionState",
            &[&catalog_promotion.call("getCode", &[])?],
        )?],
    )?;
    if catalog_promotion.call("isEnabled", &[])?.is_truthy() {
        this.get("commandBus")?.call(
            "dispatch",
            &[&construct(
                r"Sylius\Bundle\CoreBundle\CatalogPromotion\Command\DisableCatalogPromotion",
                &[&catalog_promotion.call("getCode", &[])?],
            )?],
        )?;
    }
    this.get("commandBus")?.call(
        "dispatch",
        &[&construct(
            r"Sylius\Bundle\CoreBundle\CatalogPromotion\Command\RemoveCatalogPromotion",
            &[&catalog_promotion.call("getCode", &[])?],
        )?],
    )?;
    Ok(Value::Null)
}
