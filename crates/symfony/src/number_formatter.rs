//! `new NumberFormatter(...)`.
//!
//! Upstream: none

use std::sync::{Mutex, PoisonError};

use php_class::prelude::*;
use php_class::service::register_constructor;
use php2rs_compatibility_tools::intl_format::{Error, Number, NumberFormatter};
use php2rs_compatibility_tools::value::PhpObject;

const CLASS: &str = "NumberFormatter";

/// Registers the constructor.
pub fn declare() {
    register_constructor(CLASS, new);
}

/// The formatter keeps the code of its last error, so one call at a time
/// uses it.
#[derive(Debug)]
struct Formatter(Mutex<NumberFormatter>);

impl PhpObject for Formatter {
    fn class(&self) -> &str {
        CLASS
    }

    fn properties(&self) -> PhpArray {
        PhpArray::new()
    }

    fn methods(&self) -> Vec<String> {
        [
            "format",
            "formatCurrency",
            "getErrorCode",
            "getErrorMessage",
            "getPattern",
        ]
        .map(str::to_owned)
        .to_vec()
    }

    fn call_method(&self, name: &str, arguments: &[Value]) -> Option<Outcome> {
        let formatter = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        Some(match name.to_ascii_lowercase().as_str() {
            "format" => format(&formatter, arguments),
            "formatcurrency" => format_currency(&formatter, arguments),
            "geterrorcode" => Ok(Value::from(i64::from(formatter.get_error_code()))),
            "geterrormessage" => Ok(formatter.get_error_message().into()),
            "getpattern" => Ok(formatter.pattern().into()),
            _ => return None,
        })
    }
}

/// `__construct($locale, $style, $pattern)`. No style has a pattern here:
/// the port does not write `PATTERN_DECIMAL`.
fn new(arguments: &[Value]) -> Outcome {
    let [locale, style, ..] = arguments else {
        let message = format!(
            "NumberFormatter::__construct() expects at least 2 arguments, {} given",
            arguments.len()
        );
        return Err(Thrown::new("ArgumentCountError", message, 0));
    };
    let locale = match locale {
        Value::Null => None,
        locale => Some(locale.text()?),
    };
    NumberFormatter::new(locale.as_deref(), integer(style))
        .map(|formatter| Value::new_object(Formatter(Mutex::new(formatter))))
        .map_err(|error| thrown(&error))
}

/// `format($num, $type)`.
fn format(formatter: &NumberFormatter, arguments: &[Value]) -> Outcome {
    let number = match arguments.first() {
        Some(Value::Int(number)) => Number::Int(*number),
        number => Number::Float(number.map_or(0.0, ops::to_float)),
    };
    let kind = arguments.get(1).map_or(0, integer);
    text_or_false(formatter.format(number, kind))
}

/// `formatCurrency($amount, $currency)`.
fn format_currency(formatter: &NumberFormatter, arguments: &[Value]) -> Outcome {
    let [amount, currency] = arguments else {
        let message = format!(
            "NumberFormatter::formatCurrency() expects exactly 2 arguments, {} given",
            arguments.len()
        );
        return Err(Thrown::new("ArgumentCountError", message, 0));
    };
    text_or_false(formatter.format_currency(ops::to_float(amount), &currency.text()?))
}

fn text_or_false(text: Result<Option<String>, Error>) -> Outcome {
    let text = text.map_err(|error| thrown(&error))?;
    Ok(text.map_or(Value::Bool(false), Value::from))
}

/// A style or type that is not a C `int` is one that ICU does not know.
fn integer(value: &Value) -> i32 {
    i32::try_from(value.int()).unwrap_or(i32::MAX)
}

fn thrown(error: &Error) -> Thrown {
    let class = match error {
        Error::IntlException(_) => "IntlException",
        Error::ValueError(_) => "ValueError",
        Error::Unsupported(_) => "RuntimeException",
    };
    Thrown::new(class, error.to_string(), 0)
}
