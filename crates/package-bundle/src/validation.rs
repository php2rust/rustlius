//! Conditions of `validate()` that several configurations have.
//!
//! Upstream: none

use php2rs_compatibility_tools::value::Value;
use php2rs_compatibility_tools::value::date_interval::DateInterval;

/// `new \DateInterval($value)` throws.
pub fn is_no_interval(value: &Value) -> bool {
    value
        .to_php_string()
        .is_none_or(|text| !matches!(DateInterval::new(text.as_ref()), Ok(Ok(_))))
}

/// `!is_string($value)`.
pub fn is_no_string(value: &Value) -> bool {
    !matches!(value, Value::String(_))
}
