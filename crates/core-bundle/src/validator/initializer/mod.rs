//! `sylius/sylius src/Sylius/Bundle/CoreBundle/Validator/Initializer`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/Validator/Initializer

pub mod customer_initializer;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    customer_initializer::declare();
}
