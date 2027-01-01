//! `BatchedApplyCatalogPromotionsOnVariantsCommandDispatcher`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/CatalogPromotion/CommandDispatcher/BatchedApplyCatalogPromotionsOnVariantsCommandDispatcher.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\CoreBundle\CatalogPromotion\CommandDispatcher\BatchedApplyCatalogPromotionsOnVariantsCommandDispatcher";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS).implements(&[r"Sylius\Bundle\CoreBundle\CatalogPromotion\CommandDispatcher\ApplyCatalogPromotionsOnVariantsCommandDispatcherInterface"])
.import(&[r"Symfony\Component\Messenger\MessageBusInterface"])
.property("private MessageBusInterface $messageBus")
.property("private int $size")
.method("__construct(MessageBusInterface $messageBus, int $size)", constructor)
.method("updateVariants(array $variantsCodes): void", update_variants)
.register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("messageBus", args[0].clone())?;
    this.set("size", args[1].clone())?;
    Ok(Value::Null)
}

/// `updateVariants()`.
fn update_variants(this: &Value, args: &[Value]) -> Outcome {
    let variants_codes = &args[0];
    let batched_variants = php::array_chunk(&[variants_codes, &this.get("size")?])?;
    for (_, batch) in batched_variants.pairs()? {
        this.get("messageBus")?.call("dispatch", &[&construct(r"Sylius\Bundle\CoreBundle\CatalogPromotion\Command\ApplyCatalogPromotionsOnVariants", &[&batch])?])?;
    }
    Ok(Value::Null)
}
