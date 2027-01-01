//! `TaxonFilter`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Core/Promotion/Filter/TaxonFilter.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Core\Promotion\Filter\TaxonFilter";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Component\Core\Promotion\Filter\FilterInterface"])
        .import(&[r"Sylius\Component\Core\Model\ProductInterface"])
        .method("filter(array $items, array $configuration): array", filter)
        .method(
            "private hasProductValidTaxon(ProductInterface $product, array $taxonCodes): bool",
            has_product_valid_taxon,
        )
        .register();
}

/// `filter()`.
fn filter(this: &Value, args: &[Value]) -> Outcome {
    let items = &args[0];
    let configuration = &args[1];
    if !configuration
        .item(&Value::from("filters"))?
        .item(&Value::from("taxons_filter"))?
        .item(&Value::from("taxons"))?
        .is_truthy()
    {
        return Ok(items.clone());
    }
    let mut filtered_items = Value::from(PhpArray::new());
    for (_, item) in items.pairs()? {
        if this
            .call(
                "hasProductValidTaxon",
                &[
                    &item.call("getProduct", &[])?,
                    &configuration
                        .item(&Value::from("filters"))?
                        .item(&Value::from("taxons_filter"))?
                        .item(&Value::from("taxons"))?,
                ],
            )?
            .is_truthy()
        {
            php::assign(&mut filtered_items, &[None], item.clone())?;
        }
    }
    Ok(filtered_items)
}

/// `hasProductValidTaxon()`.
fn has_product_valid_taxon(_: &Value, args: &[Value]) -> Outcome {
    let product = &args[0];
    let taxon_codes = &args[1];
    for (_, taxon) in product.call("getTaxons", &[])?.pairs()? {
        if php::in_array(&[
            &taxon.call("getCode", &[])?,
            taxon_codes,
            &Value::from(true),
        ])?
        .is_truthy()
        {
            return Ok(Value::from(true));
        }
    }
    Ok(Value::from(false))
}
