//! `VariantResolverExtension`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/Twig/VariantResolverExtension.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\CoreBundle\Twig\VariantResolverExtension";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Twig\Extension\AbstractExtension")
        .import(&[r"Sylius\Component\Product\Resolver\ProductVariantResolverInterface"])
        .property("private readonly ProductVariantResolverInterface $productVariantResolver")
        .method(
            "__construct(ProductVariantResolverInterface $productVariantResolver)",
            constructor,
        )
        .method("getFilters(): array", get_filters)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("productVariantResolver", args[0].clone())?;
    Ok(Value::Null)
}

/// `getFilters()`.
fn get_filters(this: &Value, _: &[Value]) -> Outcome {
    Ok(Value::from(php_array![construct(
        r"Twig\TwigFilter",
        &[
            &Value::from("sylius_resolve_variant"),
            &Value::from(php_array![
                this.get("productVariantResolver")?,
                "getVariant"
            ])
        ]
    )?]))
}
