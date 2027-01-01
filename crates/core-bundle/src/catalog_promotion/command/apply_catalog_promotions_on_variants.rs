//! `ApplyCatalogPromotionsOnVariants`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/CatalogPromotion/Command/ApplyCatalogPromotionsOnVariants.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str =
    r"Sylius\Bundle\CoreBundle\CatalogPromotion\Command\ApplyCatalogPromotionsOnVariants";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .property("array $variantsCodes")
        .method("__construct(array $variantsCodes)", constructor)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("variantsCodes", args[0].clone())?;
    Ok(Value::Null)
}
