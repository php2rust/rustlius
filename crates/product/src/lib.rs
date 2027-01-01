//! The product component of the shop.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Product

pub mod checker;
pub mod exception;
pub mod factory;
pub mod generator;
pub mod model;
pub mod resolver;

use std::sync::Once;

/// Registers the classes of the package, and those that it needs.
pub fn declare() {
    static DECLARED: Once = Once::new();
    DECLARED.call_once(|| {
        attribute::declare();
        resource::declare();
        model::declare();
        checker::declare();
        exception::declare();
        factory::declare();
        generator::declare();
        resolver::declare();
    });
}
