//! The resource component of the shop.
//!
//! Upstream: sylius/resource src/Component

pub mod exception;
pub mod model;

use std::sync::Once;

/// Registers the classes of the package, and those that it needs.
pub fn declare() {
    static DECLARED: Once = Once::new();
    DECLARED.call_once(|| {
        doctrine_extensions::declare();
        model::declare();
    });
}
