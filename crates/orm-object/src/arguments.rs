//! The arguments of a call, as the types of the ORM.
//!
//! Upstream: none

use php_class::{Outcome, Php as _};
use php2rs_compatibility_tools::value::object::EnumCase;
use php2rs_compatibility_tools::value::{Object, PhpArray, Thrown, Value, ops};
use php2rs_doctrine_dbal::{ArrayParameterType, ParameterType, WrapperParameterType};

/// The argument at `index`, or `null`.
pub(crate) fn value(arguments: &[Value], index: usize) -> Value {
    arguments.get(index).cloned().unwrap_or_default()
}

pub(crate) fn text(arguments: &[Value], index: usize) -> Outcome<String> {
    value(arguments, index).text()
}

/// The text, or `None` for `null`.
pub(crate) fn optional_text(arguments: &[Value], index: usize) -> Outcome<Option<String>> {
    match arguments.get(index) {
        None | Some(Value::Null) => Ok(None),
        Some(value) => value.text().map(Some),
    }
}

/// The number, or `None` for `null`.
pub(crate) fn optional_int(arguments: &[Value], index: usize) -> Option<i64> {
    match arguments.get(index) {
        None | Some(Value::Null) => None,
        Some(value) => Some(ops::to_int(value)),
    }
}

pub(crate) fn array(arguments: &[Value], index: usize) -> PhpArray {
    match arguments.get(index) {
        Some(Value::Array(array)) => array.clone(),
        _ => PhpArray::new(),
    }
}

/// The array, or `None` for `null`.
pub(crate) fn optional_array(arguments: &[Value], index: usize) -> Option<PhpArray> {
    match arguments.get(index) {
        Some(Value::Array(array)) => Some(array.clone()),
        _ => None,
    }
}

pub(crate) fn object(arguments: &[Value], index: usize, method: &str) -> Outcome<Object> {
    let value = value(arguments, index);
    value.as_object().cloned().ok_or_else(|| {
        let message = format!(
            "{method}(): Argument #{} must be of type object, {} given",
            index + 1,
            value.debug_type()
        );
        Thrown::new("TypeError", message, 0)
    })
}

/// The type of a parameter: the name of a type, or a case of one of the
/// enums of DBAL.
pub(crate) fn parameter_type(value: &Value) -> Outcome<Option<WrapperParameterType>> {
    Ok(match value {
        Value::Null => None,
        Value::Object(case) => {
            let name = value.get("name")?.text()?;
            let is_array = case.class().ends_with("ArrayParameterType");
            Some(if is_array {
                array_type(&name).into()
            } else {
                single_type(&name).into()
            })
        }
        value => Some(value.text()?.as_str().into()),
    })
}

/// The PHP value of a type: the case of an enum, or the name of a type.
pub(crate) fn type_value(kind: &WrapperParameterType) -> Value {
    let case = |class: &str, name: &str| Value::Object(EnumCase::new(class, name, None).object());
    match kind {
        WrapperParameterType::Parameter(kind) => {
            let name = match kind {
                ParameterType::Null => "NULL",
                ParameterType::Integer => "INTEGER",
                ParameterType::String => "STRING",
                ParameterType::LargeObject => "LARGE_OBJECT",
                ParameterType::Boolean => "BOOLEAN",
                ParameterType::Binary => "BINARY",
                ParameterType::Ascii => "ASCII",
            };
            case(r"Doctrine\DBAL\ParameterType", name)
        }
        WrapperParameterType::Array(kind) => {
            let name = match kind {
                ArrayParameterType::Integer => "INTEGER",
                ArrayParameterType::String => "STRING",
                ArrayParameterType::Ascii => "ASCII",
                ArrayParameterType::Binary => "BINARY",
            };
            case(r"Doctrine\DBAL\ArrayParameterType", name)
        }
        WrapperParameterType::Name(name) => Value::String(name.clone()),
        WrapperParameterType::Type(_) => Value::Null,
    }
}

fn array_type(name: &str) -> ArrayParameterType {
    match name {
        "INTEGER" => ArrayParameterType::Integer,
        "ASCII" => ArrayParameterType::Ascii,
        "BINARY" => ArrayParameterType::Binary,
        _ => ArrayParameterType::String,
    }
}

fn single_type(name: &str) -> ParameterType {
    match name {
        "NULL" => ParameterType::Null,
        "INTEGER" => ParameterType::Integer,
        "LARGE_OBJECT" => ParameterType::LargeObject,
        "BOOLEAN" => ParameterType::Boolean,
        "BINARY" => ParameterType::Binary,
        "ASCII" => ParameterType::Ascii,
        _ => ParameterType::String,
    }
}
