//! `sylius/sylius src/Sylius/Component/Core/Uploader`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Core/Uploader

pub mod image_uploader;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    image_uploader::declare();
}
