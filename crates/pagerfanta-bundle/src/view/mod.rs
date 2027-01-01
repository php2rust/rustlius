//! `pagerfanta/pagerfanta lib/Twig/View`.
//!
//! Upstream: pagerfanta/pagerfanta lib/Twig/View

pub mod container_backed_immutable_view_factory;
pub mod twig_view;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    container_backed_immutable_view_factory::declare();
    twig_view::declare();
}
