//! `ChannelPriceHistoryConfig`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Core/Model/ChannelPriceHistoryConfig.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Core\Model\ChannelPriceHistoryConfig";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[
            r"Sylius\Component\Core\Model\ChannelPriceHistoryConfigInterface",
            r"Sylius\Resource\Model\ResourceInterface",
        ])
        .import(&[r"Doctrine\Common\Collections\Collection"])
        .property("protected $id")
        .property("protected int $lowestPriceForDiscountedProductsCheckingPeriod = 30")
        .property("protected bool $lowestPriceForDiscountedProductsVisible = true")
        .property("protected Collection $taxonsExcludedFromShowingLowestPrice")
        .method("__construct()", constructor)
        .getter("getId()", "id")
        .getter(
            "getLowestPriceForDiscountedProductsCheckingPeriod(): int",
            "lowestPriceForDiscountedProductsCheckingPeriod",
        )
        .setter(
            "setLowestPriceForDiscountedProductsCheckingPeriod(int $periodInDays): void",
            "lowestPriceForDiscountedProductsCheckingPeriod",
        )
        .getter(
            "isLowestPriceForDiscountedProductsVisible(): bool",
            "lowestPriceForDiscountedProductsVisible",
        )
        .setter(
            "setLowestPriceForDiscountedProductsVisible(bool $visible = true): void",
            "lowestPriceForDiscountedProductsVisible",
        )
        .getter(
            "getTaxonsExcludedFromShowingLowestPrice(): Collection",
            "taxonsExcludedFromShowingLowestPrice",
        )
        .contains(
            "hasTaxonExcludedFromShowingLowestPrice(\
                 \\Sylius\\Component\\Taxonomy\\Model\\TaxonInterface $taxon): bool",
            "taxonsExcludedFromShowingLowestPrice",
        )
        .method(
            "addTaxonExcludedFromShowingLowestPrice(\
                 \\Sylius\\Component\\Taxonomy\\Model\\TaxonInterface $taxon): void",
            add_taxon_excluded_from_showing_lowest_price,
        )
        .method(
            "removeTaxonExcludedFromShowingLowestPrice(\
                 \\Sylius\\Component\\Taxonomy\\Model\\TaxonInterface $taxon): void",
            remove_taxon_excluded_from_showing_lowest_price,
        )
        .method(
            "clearTaxonsExcludedFromShowingLowestPrice(): void",
            clear_taxons_excluded_from_showing_lowest_price,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, _: &[Value]) -> Outcome {
    this.set("taxonsExcludedFromShowingLowestPrice", collection::empty())?;
    Ok(Value::Null)
}

/// `addTaxonExcludedFromShowingLowestPrice()`.
fn add_taxon_excluded_from_showing_lowest_price(this: &Value, args: &[Value]) -> Outcome {
    let taxon = &args[0];
    if !this
        .call("hasTaxonExcludedFromShowingLowestPrice", &[taxon])?
        .is_truthy()
    {
        this.get("taxonsExcludedFromShowingLowestPrice")?
            .call("add", &[taxon])?;
    }
    Ok(Value::Null)
}

/// `removeTaxonExcludedFromShowingLowestPrice()`.
fn remove_taxon_excluded_from_showing_lowest_price(this: &Value, args: &[Value]) -> Outcome {
    let taxon = &args[0];
    if this
        .call("hasTaxonExcludedFromShowingLowestPrice", &[taxon])?
        .is_truthy()
    {
        this.get("taxonsExcludedFromShowingLowestPrice")?
            .call("removeElement", &[taxon])?;
    }
    Ok(Value::Null)
}

/// `clearTaxonsExcludedFromShowingLowestPrice()`.
fn clear_taxons_excluded_from_showing_lowest_price(this: &Value, _: &[Value]) -> Outcome {
    this.get("taxonsExcludedFromShowingLowestPrice")?
        .call("clear", &[])?;
    Ok(Value::Null)
}
