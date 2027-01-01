//! `sylius/resource/Symfony/ExpressionLanguage`.
//!
//! Upstream: sylius/resource/Symfony/ExpressionLanguage

pub mod argument_parser;
pub mod provider;
pub mod request_variables;
pub mod sylius_repositories_variables;
pub mod token_variables;
pub mod variables_collection;
pub mod vars_resolver;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    argument_parser::declare();
    provider::declare();
    request_variables::declare();
    sylius_repositories_variables::declare();
    token_variables::declare();
    variables_collection::declare();
    vars_resolver::declare();
}
