//! `sylius/resource-bundle src/Bundle/Doctrine/ORM`.
//!
//! Upstream: sylius/resource-bundle src/Bundle/Doctrine/ORM

pub mod create_paginator;
pub mod entity_repository;
pub mod form;
pub mod resource_log_entry_repository;
pub mod resource_repository;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    entity_repository::declare();
    form::declare();
    resource_log_entry_repository::declare();
}
