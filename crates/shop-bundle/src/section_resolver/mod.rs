//! `sylius/sylius src/Sylius/Bundle/ShopBundle/SectionResolver`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ShopBundle/SectionResolver

pub mod shop_customer_account_sub_section;
pub mod shop_section;
pub mod shop_uri_based_section_resolver;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    shop_section::declare();
    shop_customer_account_sub_section::declare();
    shop_uri_based_section_resolver::declare();
}
