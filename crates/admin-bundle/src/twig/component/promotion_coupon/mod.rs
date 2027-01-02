//! `sylius/sylius src/Sylius/Bundle/AdminBundle/Twig/Component/PromotionCoupon`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/AdminBundle/Twig/Component/PromotionCoupon

pub mod generator_instruction_form_component;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    generator_instruction_form_component::declare();
}
