//! `sylius/grid-bundle src/Bundle/Parser`.
//!
//! Upstream: sylius/grid-bundle src/Bundle/Parser

pub mod options_parser;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    options_parser::declare();
}
