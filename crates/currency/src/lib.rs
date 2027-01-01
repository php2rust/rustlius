//! The currency component of the shop.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Currency

pub mod context;
pub mod converter;
pub mod model;

use std::sync::Once;

/// Registers the classes of the package, and those that it needs.
pub fn declare() {
    static DECLARED: Once = Once::new();
    DECLARED.call_once(|| {
        resource::declare();
        model::declare();
        context::declare();
        converter::declare();
    });
}
