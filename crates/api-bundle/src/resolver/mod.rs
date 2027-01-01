//! `sylius/sylius src/Sylius/Bundle/ApiBundle/Resolver`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ApiBundle/Resolver

pub mod path_prefix_based_operation_resolver;
pub mod uri_template_parent_resource_resolver;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    path_prefix_based_operation_resolver::declare();
    uri_template_parent_resource_resolver::declare();
}
