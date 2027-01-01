//! `ChannelPricingLogEntryEventListener`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/PriceHistory/EventListener/ChannelPricingLogEntryEventListener.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str =
    r"Sylius\Bundle\CoreBundle\PriceHistory\EventListener\ChannelPricingLogEntryEventListener";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
.import(&[r"Doctrine\Persistence\Event\LifecycleEventArgs", r"Sylius\Bundle\CoreBundle\PriceHistory\Processor\ProductLowestPriceBeforeDiscountProcessorInterface"])
.property("private ProductLowestPriceBeforeDiscountProcessorInterface $lowestPriceProcessor")
.method("__construct(\
                 ProductLowestPriceBeforeDiscountProcessorInterface $lowestPriceProcessor)", constructor)
.method("postPersist(LifecycleEventArgs $event): void", post_persist)
.register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("lowestPriceProcessor", args[0].clone())?;
    Ok(Value::Null)
}

/// `postPersist()`.
fn post_persist(this: &Value, args: &[Value]) -> Outcome {
    let event = &args[0];
    let entity = event.call("getObject", &[])?;
    if !entity.is_a(r"Sylius\Component\Core\Model\ChannelPricingLogEntryInterface") {
        return Ok(Value::Null);
    }
    let channel_pricing = entity.call("getChannelPricing", &[])?;
    this.get("lowestPriceProcessor")?
        .call("process", &[&channel_pricing])?;
    Ok(Value::Null)
}
