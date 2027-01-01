//! `sylius/sylius src/Sylius/Bundle/ApiBundle/Applicator`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ApiBundle/Applicator

pub mod archiving_promotion_applicator;
pub mod archiving_shipping_method_applicator;
pub mod order_state_machine_transition_applicator;
pub mod payment_state_machine_transition_applicator;
pub mod product_review_state_machine_transition_applicator;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    archiving_promotion_applicator::declare();
    archiving_shipping_method_applicator::declare();
    order_state_machine_transition_applicator::declare();
    payment_state_machine_transition_applicator::declare();
    product_review_state_machine_transition_applicator::declare();
}
