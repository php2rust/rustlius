//! `ProductVariantsParityChecker`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Product/Checker/ProductVariantsParityChecker.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Product\Checker\ProductVariantsParityChecker";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Component\Product\Checker\ProductVariantsParityCheckerInterface"])
        .import(&[
            r"Sylius\Component\Product\Model\ProductInterface",
            r"Sylius\Component\Product\Model\ProductVariantInterface",
        ])
        .method(
            "checkParity(ProductVariantInterface $variant, ProductInterface $product): bool",
            check_parity,
        )
        .method(
            "private matchOptions(\
                 ProductVariantInterface $variant, ProductVariantInterface $existingVariant): \
                 bool",
            match_options,
        )
        .register();
}

/// `checkParity()`.
fn check_parity(this: &Value, args: &[Value]) -> Outcome {
    let variant = &args[0];
    let product = &args[1];
    for (_, existing_variant) in product.call("getVariants", &[])?.pairs()? {
        if same(variant, &existing_variant)
            || !same(
                &php::count(&[&variant.call("getOptionValues", &[])?])?,
                &php::count(&[&product.call("getOptions", &[])?])?,
            )
        {
            continue;
        }
        if this
            .call("matchOptions", &[variant, &existing_variant])?
            .is_truthy()
        {
            return Ok(Value::from(true));
        }
    }
    Ok(Value::from(false))
}

/// `matchOptions()`.
fn match_options(_: &Value, args: &[Value]) -> Outcome {
    let variant = &args[0];
    let existing_variant = &args[1];
    for (_, option) in variant.call("getOptionValues", &[])?.pairs()? {
        if !existing_variant
            .call("hasOptionValue", &[&option])?
            .is_truthy()
        {
            return Ok(Value::from(false));
        }
    }
    Ok(Value::from(true))
}
