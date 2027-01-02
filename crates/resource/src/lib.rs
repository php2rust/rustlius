//! The resource component of the shop.
//!
//! Upstream: sylius/resource src/Component

mod constants;
pub mod context;
pub mod doctrine;
pub mod exception;
pub mod factory;
pub mod generator;
pub mod grid;
pub mod humanizer;
pub mod metadata;
pub mod model;
pub mod reflection;
pub mod state;
pub mod state_machine;
pub mod symfony;
pub mod translation;
pub mod twig;

use std::sync::Once;

/// Registers the classes of the package, and those that it needs.
pub fn declare() {
    static DECLARED: Once = Once::new();
    DECLARED.call_once(|| {
        constants::declare();
        doctrine_extensions::declare();
        exception::declare();
        model::declare();
        factory::declare();
        generator::declare();
        translation::declare();
        symfony::declare();
        context::declare();
        doctrine::declare();
        grid::declare();
        humanizer::declare();
        metadata::declare();
        reflection::declare();
        state::declare();
        state_machine::declare();
        twig::declare();
    });
}
