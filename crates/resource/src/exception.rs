//! The exceptions of the component.

use php_class::prelude::*;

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
