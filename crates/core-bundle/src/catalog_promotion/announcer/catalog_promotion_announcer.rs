//! `CatalogPromotionAnnouncer`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/CatalogPromotion/Announcer/CatalogPromotionAnnouncer.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str =
    r"Sylius\Bundle\CoreBundle\CatalogPromotion\Announcer\CatalogPromotionAnnouncer";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS).implements(&[r"Sylius\Bundle\CoreBundle\CatalogPromotion\Announcer\CatalogPromotionAnnouncerInterface"])
.import(&[r"Sylius\Bundle\CoreBundle\Calculator\DelayStampCalculatorInterface", r"Sylius\Component\Core\Model\CatalogPromotionInterface", r"Symfony\Component\Clock\ClockInterface", r"Symfony\Component\Messenger\MessageBusInterface"])
.property("private MessageBusInterface $eventBus")
.property("private DelayStampCalculatorInterface $delayStampCalculator")
.property("private ClockInterface $clock")
.method("__construct(\
                 MessageBusInterface $eventBus, DelayStampCalculatorInterface \
                 $delayStampCalculator, ClockInterface $clock)", constructor)
.method("dispatchCatalogPromotionCreatedEvent(\
                 CatalogPromotionInterface $catalogPromotion): void", dispatch_catalog_promotion_created_event)
.method("dispatchCatalogPromotionUpdatedEvent(\
                 CatalogPromotionInterface $catalogPromotion): void", dispatch_catalog_promotion_updated_event)
.method("private calculateStartDateStamp(CatalogPromotionInterface $catalogPromotion): array", calculate_start_date_stamp)
.method("private dispatchCatalogPromotionEndedEvent(\
                 CatalogPromotionInterface $catalogPromotion): void", dispatch_catalog_promotion_ended_event)
.register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("eventBus", args[0].clone())?;
    this.set("delayStampCalculator", args[1].clone())?;
    this.set("clock", args[2].clone())?;
    Ok(Value::Null)
}

/// `dispatchCatalogPromotionCreatedEvent()`.
fn dispatch_catalog_promotion_created_event(this: &Value, args: &[Value]) -> Outcome {
    let catalog_promotion = &args[0];
    this.get("eventBus")?.call(
        "dispatch",
        &[
            &construct(
                r"Sylius\Component\Promotion\Event\CatalogPromotionCreated",
                &[&catalog_promotion.call("getCode", &[])?],
            )?,
            &this.call("calculateStartDateStamp", &[catalog_promotion])?,
        ],
    )?;
    this.call("dispatchCatalogPromotionEndedEvent", &[catalog_promotion])?;
    Ok(Value::Null)
}

/// `dispatchCatalogPromotionUpdatedEvent()`.
fn dispatch_catalog_promotion_updated_event(this: &Value, args: &[Value]) -> Outcome {
    let catalog_promotion = &args[0];
    if ops::less(
        &this.get("clock")?.call("now", &[])?,
        &catalog_promotion.call("getStartDate", &[])?,
    ) {
        this.get("eventBus")?.call(
            "dispatch",
            &[
                &construct(
                    r"Sylius\Component\Promotion\Event\CatalogPromotionUpdated",
                    &[&catalog_promotion.call("getCode", &[])?],
                )?,
                &Value::from(PhpArray::new()),
            ],
        )?;
    }
    this.get("eventBus")?.call(
        "dispatch",
        &[
            &construct(
                r"Sylius\Component\Promotion\Event\CatalogPromotionUpdated",
                &[&catalog_promotion.call("getCode", &[])?],
            )?,
            &this.call("calculateStartDateStamp", &[catalog_promotion])?,
        ],
    )?;
    this.call("dispatchCatalogPromotionEndedEvent", &[catalog_promotion])?;
    Ok(Value::Null)
}

/// `calculateStartDateStamp()`.
fn calculate_start_date_stamp(this: &Value, args: &[Value]) -> Outcome {
    let catalog_promotion = &args[0];
    if !catalog_promotion.call("getStartDate", &[])?.is_null() {
        return Ok(Value::from(php_array![
            this.get("delayStampCalculator")?.call(
                "calculate",
                &[
                    &this.get("clock")?.call("now", &[])?,
                    &catalog_promotion.call("getStartDate", &[])?
                ]
            )?
        ]));
    }
    Ok(Value::from(PhpArray::new()))
}

/// `dispatchCatalogPromotionEndedEvent()`.
fn dispatch_catalog_promotion_ended_event(this: &Value, args: &[Value]) -> Outcome {
    let catalog_promotion = &args[0];
    if !catalog_promotion.call("getEndDate", &[])?.is_null() {
        this.get("eventBus")?.call(
            "dispatch",
            &[
                &construct(
                    r"Sylius\Component\Promotion\Event\CatalogPromotionEnded",
                    &[&catalog_promotion.call("getCode", &[])?],
                )?,
                &Value::from(php_array![this.get("delayStampCalculator")?.call(
                    "calculate",
                    &[
                        &this.get("clock")?.call("now", &[])?,
                        &catalog_promotion.call("getEndDate", &[])?
                    ]
                )?]),
            ],
        )?;
    }
    Ok(Value::Null)
}
