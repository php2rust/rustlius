//! The user component of the shop.
//!
//! Upstream: sylius/sylius src/Sylius/Component/User

pub mod canonicalizer;
pub mod model;
pub mod security;

use std::sync::Once;

/// Registers the classes of the package, and those that it needs.
pub fn declare() {
    static DECLARED: Once = Once::new();
    DECLARED.call_once(|| {
        resource::declare();
        model::declare();
        canonicalizer::declare();
        security::declare();
    });
}
