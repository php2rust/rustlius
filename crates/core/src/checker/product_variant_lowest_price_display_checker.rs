//! `ProductVariantLowestPriceDisplayChecker`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Core/Checker/ProductVariantLowestPriceDisplayChecker.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Core\Checker\ProductVariantLowestPriceDisplayChecker";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[
            r"Sylius\Component\Core\Checker\ProductVariantLowestPriceDisplayCheckerInterface",
        ])
        .import(&[r"Sylius\Component\Core\Model\ProductVariantInterface"])
        .method(
            "isLowestPriceDisplayable(\
                 ProductVariantInterface $productVariant, array $context): bool",
            is_lowest_price_displayable,
        )
        .method(
            "private isAnyTaxonExcluded(array $taxons, array $excludedTaxons): bool",
            is_any_taxon_excluded,
        )
        .method(
            "private isCommonPart(array $firstArray, array $secondArray): bool",
            is_common_part,
        )
        .register();
}

/// `isLowestPriceDisplayable()`.
fn is_lowest_price_displayable(this: &Value, args: &[Value]) -> Outcome {
    let product_variant = &args[0];
    let context = &args[1];
    assert::key_exists(&[context, &Value::from("channel")])?;
    let channel = context.item(&Value::from("channel"))?;
    assert::is_instance_of(&[
        &channel,
        &Value::from(r"Sylius\Component\Core\Model\ChannelInterface"),
    ])?;
    let channel_price_history_config = channel.call("getChannelPriceHistoryConfig", &[])?;
    if channel_price_history_config.is_null()
        || !channel_price_history_config
            .call("isLowestPriceForDiscountedProductsVisible", &[])?
            .is_truthy()
    {
        return Ok(Value::from(false));
    }
    let product = product_variant.call("getProduct", &[])?;
    let taxons = product.call("getTaxons", &[])?;
    if taxons.call("isEmpty", &[])?.is_truthy() {
        return Ok(Value::from(true));
    }
    let excluded_taxons =
        channel_price_history_config.call("getTaxonsExcludedFromShowingLowestPrice", &[])?;
    if excluded_taxons.call("isEmpty", &[])?.is_truthy() {
        return Ok(Value::from(true));
    }
    Ok(Value::from(
        !this
            .call(
                "isAnyTaxonExcluded",
                &[
                    &taxons.call("toArray", &[])?,
                    &excluded_taxons.call("toArray", &[])?,
                ],
            )?
            .is_truthy(),
    ))
}

/// `isAnyTaxonExcluded()`.
fn is_any_taxon_excluded(this: &Value, args: &[Value]) -> Outcome {
    let taxons = &args[0];
    let excluded_taxons = &args[1];
    if this
        .call("isCommonPart", &[taxons, excluded_taxons])?
        .is_truthy()
    {
        return Ok(Value::from(true));
    }
    for (_, excluded_taxon) in excluded_taxons.pairs()? {
        let children = excluded_taxon.call("getChildren", &[])?;
        if !children.call("isEmpty", &[])?.is_truthy() {
            if this
                .call(
                    "isAnyTaxonExcluded",
                    &[taxons, &children.call("toArray", &[])?],
                )?
                .is_truthy()
            {
                return Ok(Value::from(true));
            }
        }
    }
    Ok(Value::from(false))
}

/// `isCommonPart()`.
fn is_common_part(_: &Value, args: &[Value]) -> Outcome {
    let first_array = &args[0];
    let second_array = &args[1];
    Ok(Value::from(ops::less(
        &Value::from(0),
        &php::count(&[&php::array_uintersect(&[
            first_array,
            second_array,
            &php::closure(move |args| {
                let first_taxon = &args[0];
                let second_taxon = &args[1];
                Ok(Value::from(ops::spaceship(
                    &first_taxon.call("getCode", &[])?,
                    &second_taxon.call("getCode", &[])?,
                )))
            }),
        ])?])?,
    )))
}
