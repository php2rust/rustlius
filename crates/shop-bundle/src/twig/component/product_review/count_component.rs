//! `CountComponent`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ShopBundle/Twig/Component/ProductReview/CountComponent.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\ShopBundle\Twig\Component\ProductReview\CountComponent";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .uses(twig_hooks_bundle::twig::component::hookable_component::hookable_component)
        .import(&[
            r"Sylius\Component\Core\Model\ProductInterface",
            r"Sylius\Component\Core\Repository\ProductReviewRepositoryInterface",
        ])
        .property("ProductInterface $product")
        .property("protected readonly ProductReviewRepositoryInterface $productReviewRepository")
        .method(
            "__construct(ProductReviewRepositoryInterface $productReviewRepository)",
            constructor,
        )
        .method("countReviews(): int", count_reviews)
        .attribute("", "AsTwigComponent", &[])
        .attribute(
            "countReviews",
            "ExposeInTemplate",
            &[("0", "reviews_count".into())],
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("productReviewRepository", args[0].clone())?;
    Ok(Value::Null)
}

/// `countReviews()`.
fn count_reviews(this: &Value, _: &[Value]) -> Outcome {
    this.get("productReviewRepository")?
        .call("countAcceptedByProduct", &[&this.get("product")?])
}
