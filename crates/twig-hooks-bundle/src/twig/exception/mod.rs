//! `sylius/twig-hooks src/Twig/Exception`.
//!
//! Upstream: sylius/twig-hooks src/Twig/Exception

pub mod no_hook_name_provided_exception;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    no_hook_name_provided_exception::declare();
}
