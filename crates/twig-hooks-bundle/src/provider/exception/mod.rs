//! `sylius/twig-hooks src/Provider/Exception`.
//!
//! Upstream: sylius/twig-hooks src/Provider/Exception

pub mod invalid_expression_exception;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    invalid_expression_exception::declare();
}
