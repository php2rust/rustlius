//! `sylius/sylius src/Sylius/Bundle/CoreBundle/Form/Type`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/Form/Type

pub mod address_choice_type;
pub mod amount_type;
pub mod catalog_promotion_action;
pub mod catalog_promotion_scope;
pub mod channel_collection_type;
pub mod channel_price_history_config_type;
pub mod checkout;
pub mod contact_type;
pub mod customer;
pub mod grid;
pub mod image_type;
pub mod order;
pub mod product;
pub mod product_taxon_position_type;
pub mod promotion;
pub mod shipping;
pub mod shop_billing_data_type;
pub mod tax_calculation_strategy_choice_type;
pub mod taxon;
pub mod user;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    address_choice_type::declare();
    amount_type::declare();
    catalog_promotion_action::declare();
    catalog_promotion_scope::declare();
    channel_collection_type::declare();
    channel_price_history_config_type::declare();
    checkout::declare();
    contact_type::declare();
    customer::declare();
    grid::declare();
    image_type::declare();
    order::declare();
    product::declare();
    product_taxon_position_type::declare();
    promotion::declare();
    shipping::declare();
    shop_billing_data_type::declare();
    tax_calculation_strategy_choice_type::declare();
    taxon::declare();
    user::declare();
}
