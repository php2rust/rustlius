//! `sylius/sylius src/Sylius/Component/Core/Checker`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Core/Checker

pub mod cli_context_checker;
pub mod eligibility;
pub mod order_payment_method_selection_availability_checker;
pub mod order_payment_method_selection_requirement_checker;
pub mod order_shipping_method_selection_requirement_checker;
pub mod product_variant_lowest_price_display_checker;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    cli_context_checker::declare();
    eligibility::declare();
    order_payment_method_selection_availability_checker::declare();
    order_payment_method_selection_requirement_checker::declare();
    order_shipping_method_selection_requirement_checker::declare();
    product_variant_lowest_price_display_checker::declare();
}
