//! The taxonomy component of the shop.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Taxonomy

mod constants;
pub mod exception;
pub mod factory;
pub mod generator;
pub mod model;

use std::sync::Once;

/// Registers the classes of the package, and those that it needs.
pub fn declare() {
    static DECLARED: Once = Once::new();
    DECLARED.call_once(|| {
        constants::declare();
        resource::declare();
        model::declare();
        exception::declare();
        factory::declare();
        generator::declare();
    });
}
