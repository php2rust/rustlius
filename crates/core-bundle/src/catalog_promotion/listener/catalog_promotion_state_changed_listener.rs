//! `CatalogPromotionStateChangedListener`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/CatalogPromotion/Listener/CatalogPromotionStateChangedListener.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str =
    r"Sylius\Bundle\CoreBundle\CatalogPromotion\Listener\CatalogPromotionStateChangedListener";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .import(&[
            r"Sylius\Component\Promotion\Event\CatalogPromotionCreated",
            r"Sylius\Component\Promotion\Event\CatalogPromotionEnded",
            r"Sylius\Component\Promotion\Event\CatalogPromotionUpdated",
            r"Symfony\Component\Messenger\MessageBusInterface",
        ])
        .property("private MessageBusInterface $messageBus")
        .method("__construct(MessageBusInterface $messageBus)", constructor)
        .method(
            "__invoke(\
                 CatalogPromotionCreated|CatalogPromotionEnded|CatalogPromotionUpdated $event): \
                 void",
            invoke,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("messageBus", args[0].clone())?;
    Ok(Value::Null)
}

/// `__invoke()`.
fn invoke(this: &Value, args: &[Value]) -> Outcome {
    let event = &args[0];
    this.get("messageBus")?.call(
        "dispatch",
        &[&construct(
            r"Sylius\Bundle\CoreBundle\CatalogPromotion\Command\UpdateCatalogPromotionState",
            &[&event.get("code")?],
        )?],
    )?;
    Ok(Value::Null)
}
