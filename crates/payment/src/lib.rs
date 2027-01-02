//! The payment component of the shop.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Payment

mod constants;
pub mod encryption;
pub mod exception;
pub mod factory;
pub mod model;
pub mod resolver;

use std::sync::Once;

/// Registers the classes of the package, and those that it needs.
pub fn declare() {
    static DECLARED: Once = Once::new();
    DECLARED.call_once(|| {
        constants::declare();
        resource::declare();
        model::declare();
        encryption::declare();
        exception::declare();
        factory::declare();
        resolver::declare();
    });
}
