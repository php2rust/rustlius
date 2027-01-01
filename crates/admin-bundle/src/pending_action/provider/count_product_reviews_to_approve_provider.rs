//! `CountProductReviewsToApproveProvider`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/AdminBundle/PendingAction/Provider/CountProductReviewsToApproveProvider.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str =
    r"Sylius\Bundle\AdminBundle\PendingAction\Provider\CountProductReviewsToApproveProvider";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[
            r"Sylius\Bundle\AdminBundle\PendingAction\Provider\PendingActionCountProviderInterface",
        ])
        .import(&[
            r"Sylius\Component\Core\Model\ChannelInterface",
            r"Sylius\Component\Core\Repository\ProductReviewRepositoryInterface",
        ])
        .property("private ProductReviewRepositoryInterface $productReviewRepository")
        .method(
            "__construct(ProductReviewRepositoryInterface $productReviewRepository)",
            constructor,
        )
        .method("count(?ChannelInterface $channel = null): int", count)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("productReviewRepository", args[0].clone())?;
    Ok(Value::Null)
}

/// `count()`.
fn count(this: &Value, _: &[Value]) -> Outcome {
    this.get("productReviewRepository")?.call("countNew", &[])
}
