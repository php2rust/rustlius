//! `sylius/resource-bundle src/Bundle/Grid/Parser`.
//!
//! Upstream: sylius/resource-bundle src/Bundle/Grid/Parser

pub mod options_parser;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    options_parser::declare();
}
