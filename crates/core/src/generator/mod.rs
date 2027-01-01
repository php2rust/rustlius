//! `sylius/sylius src/Sylius/Component/Core/Generator`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Core/Generator

pub mod uploaded_image_path_generator;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    uploaded_image_path_generator::declare();
}
