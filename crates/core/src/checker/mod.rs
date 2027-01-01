//! `sylius/sylius src/Sylius/Component/Core/Checker`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Core/Checker

pub mod cli_context_checker;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    cli_context_checker::declare();
}
