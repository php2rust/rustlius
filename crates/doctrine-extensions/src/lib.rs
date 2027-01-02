//! Extensions of Doctrine: an entity keeps the time of its changes
//! ([`timestampable`]), its place in a list ([`sortable`]), a tree ([`tree`])
//! or a log ([`loggable`]).
//!
//! Upstream: gedmo/doctrine-extensions

mod entity;
mod listener;
pub mod loggable;
mod mapping;
pub mod sluggable;
pub mod sortable;
pub mod timestampable;
pub mod tree;

use std::sync::Once;

/// Registers the classes of the package, and those that it needs.
pub fn declare() {
    static DECLARED: Once = Once::new();
    DECLARED.call_once(|| {
        loggable::declare();
        tree::repository::declare();
        tree::hydrator::register(tree::hydrator::CLASS);
    });
}
