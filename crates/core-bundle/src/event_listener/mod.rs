//! `sylius/sylius src/Sylius/Bundle/CoreBundle/EventListener`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/EventListener

pub mod canonicalizer_listener;
pub mod channel_deletion_listener;
pub mod circular_dependency_breaking_error_listener;
pub mod customer_default_address_listener;
pub mod default_username_orm_listener;
pub mod image_upload_listener;
pub mod images_remove_listener;
pub mod images_upload_listener;
pub mod locale_aware_listener;
pub mod locking_listener;
pub mod mailer_listener;
pub mod order_recalculation_listener;
pub mod password_updater_listener;
pub mod payment_pre_complete_listener;
pub mod product_deletion_listener;
pub mod product_option_value_deletion_listener;
pub mod review_create_listener;
pub mod simple_product_locking_listener;
pub mod taxon_deletion_listener;
pub mod user_impersonator_subscriber;
pub mod workflow;
pub mod x_frame_options_subscriber;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    canonicalizer_listener::declare();
    channel_deletion_listener::declare();
    circular_dependency_breaking_error_listener::declare();
    customer_default_address_listener::declare();
    default_username_orm_listener::declare();
    image_upload_listener::declare();
    images_remove_listener::declare();
    images_upload_listener::declare();
    locale_aware_listener::declare();
    locking_listener::declare();
    mailer_listener::declare();
    order_recalculation_listener::declare();
    password_updater_listener::declare();
    payment_pre_complete_listener::declare();
    product_deletion_listener::declare();
    product_option_value_deletion_listener::declare();
    review_create_listener::declare();
    simple_product_locking_listener::declare();
    taxon_deletion_listener::declare();
    user_impersonator_subscriber::declare();
    workflow::declare();
    x_frame_options_subscriber::declare();
}
