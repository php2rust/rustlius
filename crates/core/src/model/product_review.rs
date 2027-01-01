//! `ProductReview`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Core/Model/ProductReview.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Core\Model\ProductReview";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Sylius\Component\Review\Model\Review")
        .implements(&[r"Sylius\Component\Core\Model\ProductReviewInterface"])
        .register();
}
