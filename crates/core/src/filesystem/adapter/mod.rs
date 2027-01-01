//! `sylius/sylius src/Sylius/Component/Core/Filesystem/Adapter`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Core/Filesystem/Adapter

pub mod flysystem_filesystem_adapter;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    flysystem_filesystem_adapter::declare();
}
