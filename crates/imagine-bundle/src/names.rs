//! The option that keeps the `-` of the names of filter sets.
//!
//! Upstream: liip/imagine-bundle DependencyInjection/LiipImagineExtension.php

use php2rs_compatibility_tools::value::{PhpArray, Value};
use symfony_dependency_injection::bundle_support::config;
use symfony_deprecation_contracts::trigger_deprecation;

/// `getNormalizeFilterSetNames()`: the last value that is set.
pub fn normalizes(configs: &[Value]) -> Option<bool> {
    arrays(configs)
        .flat_map(|config| {
            ["normalize_filter_set_names", "normalize-filter-set-names"]
                .map(|key| config::isset(config, key).then(|| config::truthy(config, key)))
        })
        .flatten()
        .last()
}

/// `triggerFilterSetNamesNormalizationDeprecation()`.
pub fn warn(configs: &[Value]) {
    match normalizes(configs) {
        Some(false) => {}
        Some(true) => deprecate(
            "Setting the \"liip_imagine.normalize_filter_set_names\" config option to true is deprecated, set it to false and use the filter set names as written in the configuration. The option will be removed in 3.0.",
        ),
        None => {
            let renamed = renamed(configs);
            if !renamed.is_empty() {
                deprecate(&format!(
                    "Filter set names are normalized: {}. This normalization is deprecated and will be removed in 3.0, set the \"liip_imagine.normalize_filter_set_names\" config option to false and use the filter set names as written in the configuration.",
                    renamed.join(", ")
                ));
            }
        }
    }
}

/// The names that the configuration changes, each one time.
fn renamed(configs: &[Value]) -> Vec<String> {
    let mut renamed = Vec::new();
    for config in arrays(configs) {
        for key in ["filter_sets", "filter-sets"] {
            let sets = config::array(config, key);
            for name in sets.keys().map(config::key) {
                let normalized = name.replace('-', "_");
                let changes = name.contains('-') && !name.contains('_');
                if !changes || sets.contains_key(&normalized.as_str().into()) {
                    continue;
                }
                let text = format!("\"{name}\" is used as \"{normalized}\"");
                if !renamed.contains(&text) {
                    renamed.push(text);
                }
            }
        }
    }
    renamed
}

fn arrays(configs: &[Value]) -> impl Iterator<Item = &PhpArray> {
    configs.iter().filter_map(Value::as_array)
}

fn deprecate(message: &str) {
    trigger_deprecation(b"liip/imagine-bundle", b"2.19", message.as_bytes());
}
