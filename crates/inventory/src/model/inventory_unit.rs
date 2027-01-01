//! `InventoryUnit`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Inventory/Model/InventoryUnit.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Inventory\Model\InventoryUnit";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[
            r"Sylius\Component\Inventory\Model\InventoryUnitInterface",
            r"Sylius\Resource\Model\ResourceInterface",
        ])
        .property("protected $id")
        .property("protected $stockable")
        .getter("getId()", "id")
        .getter("getStockable(): ?StockableInterface", "stockable")
        .setter(
            "setStockable(StockableInterface $stockable): void",
            "stockable",
        )
        .register();
}
