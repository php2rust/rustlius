//! The review component of the shop.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Review

pub mod calculator;
pub mod factory;
pub mod model;

use std::sync::Once;

/// Registers the classes of the package, and those that it needs.
pub fn declare() {
    static DECLARED: Once = Once::new();
    DECLARED.call_once(|| {
        resource::declare();
        model::declare();
        calculator::declare();
        factory::declare();
    });
}
