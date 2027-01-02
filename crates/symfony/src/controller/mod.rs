//! `symfony/framework-bundle/Controller`.
//!
//! Upstream: symfony/framework-bundle/Controller

pub mod abstract_controller;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    abstract_controller::declare();
}
