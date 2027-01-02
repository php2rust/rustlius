//! `sylius/sylius src/Sylius/Bundle/UserBundle/Form`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/UserBundle/Form

pub mod model;
pub mod type_;
pub mod user_verified_at_to_boolean_transformer;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    model::declare();
    type_::declare();
    user_verified_at_to_boolean_transformer::declare();
}
