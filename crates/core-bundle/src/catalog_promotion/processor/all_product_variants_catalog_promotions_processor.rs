//! `AllProductVariantsCatalogPromotionsProcessor`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/CatalogPromotion/Processor/AllProductVariantsCatalogPromotionsProcessor.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\CoreBundle\CatalogPromotion\Processor\AllProductVariantsCatalogPromotionsProcessor";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS).implements(&[r"Sylius\Bundle\CoreBundle\CatalogPromotion\Processor\AllProductVariantsCatalogPromotionsProcessorInterface"])
.import(&[r"Sylius\Bundle\CoreBundle\CatalogPromotion\CommandDispatcher\ApplyCatalogPromotionsOnVariantsCommandDispatcherInterface", r"Sylius\Component\Core\Repository\ProductVariantRepositoryInterface"])
.property("private ProductVariantRepositoryInterface $productVariantRepository")
.property("private ApplyCatalogPromotionsOnVariantsCommandDispatcherInterface $commandDispatcher")
.method("__construct(\
                 ProductVariantRepositoryInterface $productVariantRepository, \
                 ApplyCatalogPromotionsOnVariantsCommandDispatcherInterface \
                 $commandDispatcher)", constructor)
.method("process(): void", process)
.register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("productVariantRepository", args[0].clone())?;
    this.set("commandDispatcher", args[1].clone())?;
    Ok(Value::Null)
}

/// `process()`.
fn process(this: &Value, _: &[Value]) -> Outcome {
    let variants_codes = this
        .get("productVariantRepository")?
        .call("getCodesOfAllVariants", &[])?;
    this.get("commandDispatcher")?
        .call("updateVariants", &[&variants_codes])?;
    Ok(Value::Null)
}
