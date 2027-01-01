//! `sylius/sylius src/Sylius/Bundle/ApiBundle/EventSubscriber`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ApiBundle/EventSubscriber

pub mod attribute_event_subscriber;
pub mod catalog_promotion_event_subscriber;
pub mod kernel_request_event_subscriber;
pub mod payment_request_event_subscriber;
pub mod product_deletion_event_subscriber;
pub mod product_slug_event_subscriber;
pub mod product_variant_event_subscriber;
pub mod taxon_deletion_event_subscriber;
pub mod taxon_slug_event_subscriber;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    attribute_event_subscriber::declare();
    catalog_promotion_event_subscriber::declare();
    kernel_request_event_subscriber::declare();
    payment_request_event_subscriber::declare();
    product_deletion_event_subscriber::declare();
    product_slug_event_subscriber::declare();
    product_variant_event_subscriber::declare();
    taxon_deletion_event_subscriber::declare();
    taxon_slug_event_subscriber::declare();
}
