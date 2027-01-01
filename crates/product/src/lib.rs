//! The product component of the shop.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Product

pub mod model;

use std::sync::Once;

/// Registers the classes of the package, and those that it needs.
pub fn declare() {
    static DECLARED: Once = Once::new();
    DECLARED.call_once(|| {
        attribute::declare();
        resource::declare();
        model::declare();
    });
}
