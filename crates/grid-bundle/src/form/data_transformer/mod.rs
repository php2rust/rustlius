//! `sylius/grid-bundle src/Bundle/Form/DataTransformer`.
//!
//! Upstream: sylius/grid-bundle src/Bundle/Form/DataTransformer

pub mod date_time_filter_transformer;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    date_time_filter_transformer::declare();
}
