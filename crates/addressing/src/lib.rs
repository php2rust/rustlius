//! The addressing component of the shop.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Addressing

pub mod checker;
pub mod comparator;
mod constants;
pub mod converter;
pub mod factory;
pub mod matcher;
pub mod model;
pub mod provider;

use std::sync::Once;

/// Registers the classes of the package, and those that it needs.
pub fn declare() {
    static DECLARED: Once = Once::new();
    DECLARED.call_once(|| {
        constants::declare();
        resource::declare();
        model::declare();
        checker::declare();
        comparator::declare();
        converter::declare();
        factory::declare();
        matcher::declare();
        provider::declare();
    });
}
