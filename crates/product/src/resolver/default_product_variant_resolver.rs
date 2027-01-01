//! `DefaultProductVariantResolver`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Product/Resolver/DefaultProductVariantResolver.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Product\Resolver\DefaultProductVariantResolver";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Component\Product\Resolver\ProductVariantResolverInterface"])
        .import(&[
            r"Sylius\Component\Product\Model\ProductInterface",
            r"Sylius\Component\Product\Model\ProductVariantInterface",
            r"Sylius\Component\Product\Repository\ProductVariantRepositoryInterface",
        ])
        .property("private readonly ProductVariantRepositoryInterface $productVariantRepository")
        .method(
            "__construct(ProductVariantRepositoryInterface $productVariantRepository)",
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
    this.set("productVariantRepository", args[0].clone())?;
    Ok(Value::Null)
}

/// `getVariant()`.
fn get_variant(this: &Value, args: &[Value]) -> Outcome {
    let subject = &args[0];
    if !subject.call("getId", &[])?.is_null() {
        let product_variants = this.get("productVariantRepository")?.call(
            "findBy",
            &[
                &Value::from(php_array!["product" => subject.clone(), "enabled" => true]),
                &Value::from(php_array!["position" => "ASC", "id" => "ASC"]),
                &Value::from(1),
            ],
        )?;
        return Ok(match product_variants.item(&Value::from(0))? {
            Value::Null => Value::Null,
            value => value,
        });
    }
    if subject
        .call("getEnabledVariants", &[])?
        .call("isEmpty", &[])?
        .is_truthy()
    {
        return Ok(Value::Null);
    }
    subject.call("getEnabledVariants", &[])?.call("first", &[])
}
