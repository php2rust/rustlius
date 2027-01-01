//! `FieldValidator`.
//!
//! Upstream: sylius/grid-bundle/src/Component/Validation/FieldValidator.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Grid\Validation\FieldValidator";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Component\Grid\Validation\FieldValidatorInterface"])
        .method(
            "validateFieldName(string $fieldName, array $enabledFields): void",
            validate_field_name,
        )
        .register();
}

/// `validateFieldName()`.
fn validate_field_name(_: &Value, args: &[Value]) -> Outcome {
    let field_name = &args[0];
    let enabled_fields = &args[1];
    let enabled_fields_names = php::array_keys(&[enabled_fields])?;
    if !php::in_array(&[field_name, &enabled_fields_names, &Value::from(true)])?.is_truthy() {
        return Err(php::exception(
            r"Symfony\Component\HttpKernel\Exception\BadRequestHttpException",
            &[&php::sprintf(&[
                &Value::from("%s is not valid field, did you mean one of these: %s?"),
                field_name,
                &php::implode(&[&Value::from(", "), &enabled_fields_names])?,
            ])?],
        )?);
    }
    Ok(Value::Null)
}
