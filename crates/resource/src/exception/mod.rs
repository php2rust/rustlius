//! `sylius/resource/Exception`.
//!
//! Upstream: sylius/resource/Exception

pub mod delete_handling_exception;
pub mod delete_resource_exception;
pub mod invalid_argument_exception;
pub mod logic_exception;
pub mod race_condition_exception;
pub mod runtime_exception;
pub mod storage_unavailable_exception;
pub mod unexpected_type_exception;
pub mod unsupported_method_exception;
pub mod update_handling_exception;
pub mod variant_with_no_options_values_exception;
pub mod write_resource_exception;

use php_class::prelude::*;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    runtime_exception::declare();
    delete_handling_exception::declare();
    write_resource_exception::declare();
    delete_resource_exception::declare();
    invalid_argument_exception::declare();
    logic_exception::declare();
    update_handling_exception::declare();
    race_condition_exception::declare();
    storage_unavailable_exception::declare();
    unexpected_type_exception::declare();
    unsupported_method_exception::declare();
    variant_with_no_options_values_exception::declare();
}

/// `new UnexpectedTypeException($value, $expectedType)`.
///
/// Upstream: sylius/resource src/Component/src/Exception/UnexpectedTypeException.php
pub fn unexpected_type(arguments: &[&Value]) -> Outcome<Thrown> {
    Ok(Thrown::new(
        r"Sylius\Resource\Exception\UnexpectedTypeException",
        format!(
            "Expected argument of type \"{}\", \"{}\" given.",
            arguments[1].text()?,
            arguments[0].debug_type()
        ),
        0,
    ))
}
