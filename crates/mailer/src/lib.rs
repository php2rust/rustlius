//! The mailer component of the shop.
//!
//! Upstream: sylius/mailer src/Component

pub mod event;
pub mod factory;
pub mod model;
pub mod modifier;
pub mod provider;
pub mod renderer;
pub mod sender;

use std::sync::Once;

/// Registers the classes of the package, and those that it needs.
pub fn declare() {
    static DECLARED: Once = Once::new();
    DECLARED.call_once(|| {
        event::declare();
        factory::declare();
        model::declare();
        modifier::declare();
        provider::declare();
        renderer::declare();
        sender::declare();
    });
}
