//! `payum/core Payum/Core/Bridge/Twig`.
//!
//! Upstream: payum/core Payum/Core/Bridge/Twig

pub mod action;
pub mod twig_factory;
pub mod twig_util;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    action::declare();
    twig_factory::declare();
    twig_util::declare();
}
