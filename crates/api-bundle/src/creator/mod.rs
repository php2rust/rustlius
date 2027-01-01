//! `sylius/sylius src/Sylius/Bundle/ApiBundle/Creator`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ApiBundle/Creator

pub mod avatar_image_creator;
pub mod product_image_creator;
pub mod taxon_image_creator;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    avatar_image_creator::declare();
    product_image_creator::declare();
    taxon_image_creator::declare();
}
