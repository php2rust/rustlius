//! `sylius/grid src/Component/Exception`.
//!
//! Upstream: sylius/grid src/Component/Exception

pub mod invalid_argument_exception;
pub mod logic_exception;
pub mod runtime_exception;
pub mod undefined_grid_exception;
pub mod unexpected_value_exception;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    invalid_argument_exception::declare();
    logic_exception::declare();
    runtime_exception::declare();
    undefined_grid_exception::declare();
    unexpected_value_exception::declare();
}
