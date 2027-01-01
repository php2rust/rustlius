//! `TaxonImage`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Core/Model/TaxonImage.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Core\Model\TaxonImage";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Sylius\Component\Core\Model\Image")
        .implements(&[r"Sylius\Component\Core\Model\TaxonImageInterface"])
        .register();
}
