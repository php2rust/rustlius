//! `sylius/sylius src/Sylius/Bundle/AdminBundle/PendingAction/Provider`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/AdminBundle/PendingAction/Provider

pub mod count_orders_to_process_provider;
pub mod count_pending_payments_provider;
pub mod count_product_reviews_to_approve_provider;
pub mod count_product_variants_out_of_stock_provider;
pub mod count_shipments_to_ship_provider;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    count_orders_to_process_provider::declare();
    count_pending_payments_provider::declare();
    count_product_reviews_to_approve_provider::declare();
    count_product_variants_out_of_stock_provider::declare();
    count_shipments_to_ship_provider::declare();
}
