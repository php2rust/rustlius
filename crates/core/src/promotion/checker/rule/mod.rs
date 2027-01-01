//! `sylius/sylius src/Sylius/Component/Core/Promotion/Checker/Rule`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Core/Promotion/Checker/Rule

pub mod cart_quantity_rule_checker;
pub mod contains_product_rule_checker;
pub mod customer_group_rule_checker;
pub mod has_taxon_rule_checker;
pub mod item_total_rule_checker;
pub mod nth_order_rule_checker;
pub mod per_channel_rule_checker;
pub mod shipping_country_rule_checker;
pub mod total_of_items_from_taxon_rule_checker;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    cart_quantity_rule_checker::declare();
    contains_product_rule_checker::declare();
    customer_group_rule_checker::declare();
    has_taxon_rule_checker::declare();
    item_total_rule_checker::declare();
    nth_order_rule_checker::declare();
    per_channel_rule_checker::declare();
    shipping_country_rule_checker::declare();
    total_of_items_from_taxon_rule_checker::declare();
}
