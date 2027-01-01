//! `sylius/sylius src/Sylius/Bundle/ApiBundle/SectionResolver`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ApiBundle/SectionResolver

pub mod admin_api_section;
pub mod admin_api_uri_based_section_resolver;
pub mod shop_api_orders_sub_section;
pub mod shop_api_section;
pub mod shop_api_uri_based_section_resolver;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    admin_api_section::declare();
    admin_api_uri_based_section_resolver::declare();
    shop_api_section::declare();
    shop_api_orders_sub_section::declare();
    shop_api_uri_based_section_resolver::declare();
}
