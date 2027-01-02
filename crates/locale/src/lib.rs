//! The locale component of the shop.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Locale

mod constants;
pub mod context;
pub mod converter;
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
        context::declare();
        provider::declare();
        converter::declare();
    });
}
