//! `sylius/twig-extra src/Twig/Extension`.
//!
//! Upstream: sylius/twig-extra src/Twig/Extension

pub mod merge_recursive_extension;
pub mod route_exists_extension;
pub mod sort_by_extension;
pub mod test_form_attribute_extension;
pub mod test_html_attribute_extension;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    merge_recursive_extension::declare();
    route_exists_extension::declare();
    sort_by_extension::declare();
    test_form_attribute_extension::declare();
    test_html_attribute_extension::declare();
}
