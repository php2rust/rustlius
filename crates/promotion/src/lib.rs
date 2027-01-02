//! The promotion component of the shop.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Promotion

pub mod action;
pub mod checker;
mod constants;
pub mod event;
pub mod exception;
pub mod factory;
pub mod generator;
pub mod model;
pub mod processor;
pub mod provider;

use std::sync::Once;

/// Registers the classes of the package, and those that it needs.
pub fn declare() {
    static DECLARED: Once = Once::new();
    DECLARED.call_once(|| {
        constants::declare();
        resource::declare();
        model::declare();
        action::declare();
        checker::declare();
        event::declare();
        exception::declare();
        factory::declare();
        generator::declare();
        processor::declare();
        provider::declare();
    });
}
