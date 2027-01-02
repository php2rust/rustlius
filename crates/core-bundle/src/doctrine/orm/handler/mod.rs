//! `sylius/sylius src/Sylius/Bundle/CoreBundle/Doctrine/ORM/Handler`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/Doctrine/ORM/Handler

pub mod resource_delete_handler;
pub mod resource_update_handler;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    resource_delete_handler::declare();
    resource_update_handler::declare();
}
