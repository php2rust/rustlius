//! `sylius/resource-bundle src/Bundle/ExpressionLanguage`.
//!
//! Upstream: sylius/resource-bundle src/Bundle/ExpressionLanguage

#[expect(
    clippy::module_inception,
    reason = "the class has the name of its namespace"
)]
pub mod expression_language;
pub mod not_null_expression_function_provider;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    expression_language::declare();
    not_null_expression_function_provider::declare();
}
