//! What PHP's array functions do with the values of a configuration.
//!
//! Upstream: none

use php2rs_compatibility_tools::value::{PhpArray, Value};

/// `array_replace_recursive($array, $replacement)`.
pub fn replace_recursive(array: &PhpArray, replacement: &PhpArray) -> PhpArray {
    let mut result = array.clone();
    for (key, value) in replacement {
        let value = match (result.get(key), value) {
            (Some(Value::Array(old)), Value::Array(new)) => {
                Value::Array(replace_recursive(old, new))
            }
            _ => value.clone(),
        };
        result.insert(key.clone(), value);
    }
    result
}
