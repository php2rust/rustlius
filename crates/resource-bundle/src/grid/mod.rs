//! `sylius/resource-bundle src/Bundle/Grid`.
//!
//! Upstream: sylius/resource-bundle src/Bundle/Grid

pub mod controller;
pub mod parser;
pub mod renderer;
pub mod view;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    controller::declare();
    parser::declare();
    renderer::declare();
    view::declare();
}
