//! `sylius/sylius src/Sylius/Bundle/ApiBundle/Exception`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ApiBundle/Exception

pub mod admin_user_not_found_exception;
pub mod cannot_remove_menu_taxon_exception;
pub mod channel_not_found_exception;
pub mod channel_pricing_channel_code_mismatch_exception;
pub mod invalid_product_attribute_value_type_exception;
pub mod invalid_request_argument_exception;
pub mod locale_is_used_exception;
pub mod no_file_uploaded_exception;
pub mod no_route_matches_exception;
pub mod order_item_not_found_exception;
pub mod order_no_longer_eligible_for_promotion;
pub mod payment_method_cannot_be_changed_exception;
pub mod payment_method_not_found_exception;
pub mod payment_not_found_exception;
pub mod product_not_found_exception;
pub mod product_variant_unprocessable_exception;
pub mod promotion_not_found_exception;
pub mod state_machine_transition_failed_exception;
pub mod taxon_not_found_exception;
pub mod translation_in_default_locale_cannot_be_removed;
pub mod translation_locale_mismatch_exception;
pub mod unprocessable_cart_exception;
pub mod user_not_found_exception;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    admin_user_not_found_exception::declare();
    cannot_remove_menu_taxon_exception::declare();
    channel_not_found_exception::declare();
    channel_pricing_channel_code_mismatch_exception::declare();
    invalid_product_attribute_value_type_exception::declare();
    invalid_request_argument_exception::declare();
    locale_is_used_exception::declare();
    no_file_uploaded_exception::declare();
    no_route_matches_exception::declare();
    order_item_not_found_exception::declare();
    order_no_longer_eligible_for_promotion::declare();
    payment_method_cannot_be_changed_exception::declare();
    payment_method_not_found_exception::declare();
    payment_not_found_exception::declare();
    product_not_found_exception::declare();
    product_variant_unprocessable_exception::declare();
    promotion_not_found_exception::declare();
    state_machine_transition_failed_exception::declare();
    taxon_not_found_exception::declare();
    translation_in_default_locale_cannot_be_removed::declare();
    translation_locale_mismatch_exception::declare();
    unprocessable_cart_exception::declare();
    user_not_found_exception::declare();
}
