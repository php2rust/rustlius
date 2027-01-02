//! `sylius/sylius src/Sylius/Bundle/ProductBundle/Form/EventSubscriber`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ProductBundle/Form/EventSubscriber

pub mod build_attributes_form_subscriber;
pub mod build_product_variant_form_subscriber;
pub mod generate_product_variants_subscriber;
pub mod product_option_field_subscriber;
pub mod simple_product_subscriber;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    build_attributes_form_subscriber::declare();
    build_product_variant_form_subscriber::declare();
    generate_product_variants_subscriber::declare();
    product_option_field_subscriber::declare();
    simple_product_subscriber::declare();
}
