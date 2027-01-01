//! `ProductCatalogPromotionsProcessor`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/CatalogPromotion/Processor/ProductCatalogPromotionsProcessor.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str =
    r"Sylius\Bundle\CoreBundle\CatalogPromotion\Processor\ProductCatalogPromotionsProcessor";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS).implements(&[r"Sylius\Bundle\CoreBundle\CatalogPromotion\Processor\ProductCatalogPromotionsProcessorInterface"])
.import(&[r"Sylius\Bundle\CoreBundle\CatalogPromotion\CommandDispatcher\ApplyCatalogPromotionsOnVariantsCommandDispatcherInterface", r"Sylius\Component\Core\Model\ProductInterface"])
.property("private ApplyCatalogPromotionsOnVariantsCommandDispatcherInterface $commandDispatcher")
.method("__construct(\
                 ApplyCatalogPromotionsOnVariantsCommandDispatcherInterface \
                 $commandDispatcher)", constructor)
.method("process(ProductInterface $product): void", process)
.register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("commandDispatcher", args[0].clone())?;
    Ok(Value::Null)
}

/// `process()`.
fn process(this: &Value, args: &[Value]) -> Outcome {
    let product = &args[0];
    let variants = product.call("getVariants", &[])?.call("toArray", &[])?;
    let variants_codes = php::array_map(&[
        &php::closure(move |args| {
            let variant = &args[0];
            variant.call("getCode", &[])
        }),
        &variants,
    ])?;
    this.get("commandDispatcher")?
        .call("updateVariants", &[&variants_codes])?;
    Ok(Value::Null)
}
