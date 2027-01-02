//! `payum/core Payum/Core/Security`.
//!
//! Upstream: payum/core Payum/Core/Security

pub mod abstract_token_factory;
pub mod generic_token_factory;
pub mod generic_token_factory_aware;
pub mod sensitive_value;
pub mod uri;
pub mod util;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    abstract_token_factory::declare();
    generic_token_factory::declare();
    sensitive_value::declare();
    util::declare();
}
