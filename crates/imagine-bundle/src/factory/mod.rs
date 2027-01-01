//! The kinds of places for pictures that the configuration can name.
//!
//! Upstream: liip/imagine-bundle DependencyInjection/Factory

pub mod loader;
pub mod resolver;

use php2rs_compatibility_tools::value::{PhpArray, Value};
use symfony_dependency_injection::bundle_support::config;

/// The public directory of the application.
pub const PUBLIC_DIRECTORY: &str = "%kernel.project_dir%/public";

/// The first key of `place`, which is the kind, and its options.
fn kind(place: &Value) -> Option<(String, PhpArray)> {
    let (kind, options) = place.as_array()?.iter().next()?;
    let options = options.as_array().cloned().unwrap_or_default();
    Some((config::key(kind), options))
}
