//! `AddProductReview`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ApiBundle/Command/Catalog/AddProductReview.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\ApiBundle\Command\Catalog\AddProductReview";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Bundle\ApiBundle\Command\IriToIdentifierConversionAwareInterface"])
        .property("readonly string $title")
        .property("readonly int $rating")
        .property("readonly string $comment")
        .property("readonly string $productCode")
        .property("readonly ?string $email")
        .method(
            "__construct(\
                 string $title, int $rating, string $comment, string $productCode, ?string \
                 $email = null)",
            constructor,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("title", args[0].clone())?;
    this.set("rating", args[1].clone())?;
    this.set("comment", args[2].clone())?;
    this.set("productCode", args[3].clone())?;
    this.set("email", args[4].clone())?;
    Ok(Value::Null)
}
