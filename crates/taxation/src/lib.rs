//! The taxation component of the shop.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Taxation

pub mod calculator;
pub mod checker;
mod constants;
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
        calculator::declare();
        checker::declare();
        resolver::declare();
    });
}
