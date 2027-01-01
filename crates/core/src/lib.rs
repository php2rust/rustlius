//! The core component of the shop.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Core

pub mod checker;
pub mod filesystem;
pub mod generator;
pub mod model;
pub mod provider;
pub mod translation;
pub mod uploader;

use std::sync::Once;

/// Registers the classes of the package, and those that it needs.
pub fn declare() {
    static DECLARED: Once = Once::new();
    DECLARED.call_once(|| {
        addressing::declare();
        channel::declare();
        customer::declare();
        order::declare();
        payment::declare();
        product::declare();
        promotion::declare();
        resource::declare();
        review::declare();
        shipping::declare();
        taxation::declare();
        taxonomy::declare();
        user::declare();
        model::declare();
        checker::declare();
        provider::declare();
        translation::declare();
        filesystem::declare();
        generator::declare();
        uploader::declare();
    });
}
