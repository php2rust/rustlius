//! `CatalogPromotionTransitions`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Promotion/Model/CatalogPromotionTransitions.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Promotion\Model\CatalogPromotionTransitions";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .method("private __construct()", constructor)
        .register();
}

/// `__construct()`.
#[expect(clippy::unnecessary_wraps, reason = "the form of a method")]
fn constructor(_: &Value, _: &[Value]) -> Outcome {
    Ok(Value::Null)
}
