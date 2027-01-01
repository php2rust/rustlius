//! `ProductTaxon`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Core/Model/ProductTaxon.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Core\Model\ProductTaxon";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[
            r"Sylius\Component\Core\Model\ProductTaxonInterface",
            r"Sylius\Component\Core\Model\PositionAwareInterface",
            r"Sylius\Resource\Model\ResourceInterface",
        ])
        .property("protected $id")
        .property("protected $product")
        .property("protected $taxon")
        .property("protected $position")
        .getter("getId()", "id")
        .getter("getProduct(): ?ProductInterface", "product")
        .setter("setProduct(?ProductInterface $product): void", "product")
        .getter("getTaxon(): ?TaxonInterface", "taxon")
        .setter("setTaxon(?TaxonInterface $taxon): void", "taxon")
        .getter("getPosition(): ?int", "position")
        .setter("setPosition(?int $position): void", "position")
        .register();
}
