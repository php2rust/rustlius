//! `ProductVariantCatalogPromotionsProcessor`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/CatalogPromotion/Processor/ProductVariantCatalogPromotionsProcessor.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str =
    r"Sylius\Bundle\CoreBundle\CatalogPromotion\Processor\ProductVariantCatalogPromotionsProcessor";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS).implements(&[r"Sylius\Bundle\CoreBundle\CatalogPromotion\Processor\ProductVariantCatalogPromotionsProcessorInterface"])
.import(&[r"Sylius\Bundle\CoreBundle\CatalogPromotion\CommandDispatcher\ApplyCatalogPromotionsOnVariantsCommandDispatcherInterface", r"Sylius\Component\Core\Model\ProductVariantInterface"])
.property("private ApplyCatalogPromotionsOnVariantsCommandDispatcherInterface $commandDispatcher")
.method("__construct(\
                 ApplyCatalogPromotionsOnVariantsCommandDispatcherInterface \
                 $commandDispatcher)", constructor)
.method("process(ProductVariantInterface $variant): void", process)
.register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("commandDispatcher", args[0].clone())?;
    Ok(Value::Null)
}

/// `process()`.
fn process(this: &Value, args: &[Value]) -> Outcome {
    let variant = &args[0];
    this.get("commandDispatcher")?.call(
        "updateVariants",
        &[&Value::from(php_array![variant.call("getCode", &[])?])],
    )?;
    Ok(Value::Null)
}
