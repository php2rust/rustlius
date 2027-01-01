//! `ListComponent`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ShopBundle/Twig/Component/ProductReview/ListComponent.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\ShopBundle\Twig\Component\ProductReview\ListComponent";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .uses(twig_hooks_bundle::twig::component::hookable_component::hookable_component)
        .import(&[
            r"Sylius\Component\Core\Model\ProductInterface",
            r"Sylius\Component\Core\Repository\ProductReviewRepositoryInterface",
        ])
        .property("ProductInterface $product")
        .property("int $count = 3")
        .property("protected readonly ProductReviewRepositoryInterface $productReviewRepository")
        .method(
            "__construct(ProductReviewRepositoryInterface $productReviewRepository)",
            constructor,
        )
        .method("productReviews(): array", product_reviews)
        .attribute("", "AsTwigComponent", &[])
        .attribute(
            "productReviews",
            "ExposeInTemplate",
            &[("0", "product_reviews".into())],
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("productReviewRepository", args[0].clone())?;
    Ok(Value::Null)
}

/// `productReviews()`.
fn product_reviews(this: &Value, _: &[Value]) -> Outcome {
    this.get("productReviewRepository")?.call(
        "findLatestByProductId",
        &[
            &this.get("product")?.call("getId", &[])?,
            &this.get("count")?,
        ],
    )
}
