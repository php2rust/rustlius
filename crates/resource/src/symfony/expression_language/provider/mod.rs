//! `sylius/resource/Symfony/ExpressionLanguage/Provider`.
//!
//! Upstream: sylius/resource/Symfony/ExpressionLanguage/Provider

pub mod throw_not_found_on_null_expression_function_provider;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    throw_not_found_on_null_expression_function_provider::declare();
}
