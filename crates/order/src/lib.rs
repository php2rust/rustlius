//! The order component of the shop.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Order

pub mod aggregator;
mod constants;
pub mod context;
pub mod factory;
pub mod model;
pub mod modifier;
pub mod processor;

use std::sync::Once;

/// Registers the classes of the package, and those that it needs.
pub fn declare() {
    static DECLARED: Once = Once::new();
    DECLARED.call_once(|| {
        constants::declare();
        resource::declare();
        model::declare();
        aggregator::declare();
        context::declare();
        factory::declare();
        modifier::declare();
        processor::declare();
    });
}
