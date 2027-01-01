//! `sylius/sylius src/Sylius/Component/Core/Promotion`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Core/Promotion

pub mod action;
pub mod applicator;
pub mod checker;
pub mod exception;
pub mod filter;
pub mod modifier;
pub mod remover;
pub mod updater;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    action::declare();
    applicator::declare();
    checker::declare();
    exception::declare();
    filter::declare();
    modifier::declare();
    remover::declare();
    updater::declare();
}
