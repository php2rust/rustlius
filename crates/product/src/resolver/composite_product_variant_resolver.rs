//! `CompositeProductVariantResolver`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Product/Resolver/CompositeProductVariantResolver.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Product\Resolver\CompositeProductVariantResolver";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Component\Product\Resolver\ProductVariantResolverInterface"])
        .import(&[
            r"Sylius\Component\Product\Model\ProductInterface",
            r"Sylius\Component\Product\Model\ProductVariantInterface",
        ])
        .property("private iterable $productVariantResolvers")
        .method(
            "__construct(iterable $productVariantResolvers)",
            constructor,
        )
        .method(
            "getVariant(ProductInterface $subject): ?ProductVariantInterface",
            get_variant,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("productVariantResolvers", args[0].clone())?;
    Ok(Value::Null)
}

/// `getVariant()`.
fn get_variant(this: &Value, args: &[Value]) -> Outcome {
    let subject = &args[0];
    for (_, resolver) in this.get("productVariantResolvers")?.pairs()? {
        let variant = resolver.call("getVariant", &[subject])?;
        if !variant.is_null() {
            return Ok(variant);
        }
    }
    Ok(Value::Null)
}
