//! What the constructors of the services use.
//!
//! Upstream: none

use php2rs_compatibility_tools::value::Value;
pub use symfony_dependency_injection::bundle_support::service::{
    Service, add_class, argument, string_argument, typed_argument,
};

/// The text of a value, as PHP gives it at a `string` parameter; empty
/// for a value without a text.
pub fn text(value: &Value) -> String {
    value
        .to_php_string_or_stringable()
        .map_or_default(|text| text.to_string_lossy().into_owned())
}
