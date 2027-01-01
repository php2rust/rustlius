//! The formats of the API: each has a list of MIME types.
//!
//! Upstream: api-platform/symfony Bundle/DependencyInjection/ApiPlatformExtension.php

use php2rs_compatibility_tools::value::{PhpArray, Value, php_array};
use symfony_dependency_injection::bundle_support::config;

/// The formats of an application.
#[derive(Debug)]
pub struct Formats {
    /// Of the requests and responses.
    pub request: PhpArray,
    /// Of the `PATCH` requests.
    pub patch: PhpArray,
    /// Of the errors.
    pub errors: PhpArray,
    /// Of the documentation.
    pub docs: PhpArray,
}

impl Formats {
    /// The formats of the configuration, with those that must exist.
    pub fn of(options: &PhpArray) -> Self {
        let section = |name| types(&config::array(options, name));
        let formats = section("formats");
        let mut errors = section("error_formats");
        if !config::isset(&errors, "json") {
            errors.insert(
                "json",
                Value::from(php_array!["application/problem+json", "application/json"]),
            );
        }
        if !config::isset(&errors, "jsonproblem") {
            errors.insert(
                "jsonproblem",
                Value::from(php_array!["application/problem+json"]),
            );
        }
        let mut patch = section("patch_formats");
        if config::isset(&formats, "jsonapi") && !config::isset(&patch, "jsonapi") {
            patch.insert(
                "jsonapi",
                Value::from(php_array!["application/vnd.api+json"]),
            );
        }
        let docs = if config::truthy(options, "enable_docs") {
            section("docs_formats")
        } else if config::isset(&formats, "jsonld") {
            php_array!["jsonld" => php_array!["application/ld+json"]]
        } else {
            PhpArray::new()
        };
        Self {
            request: formats,
            patch,
            errors,
            docs,
        }
    }

    /// The formats of the documentation that the entry point has.
    pub fn entry_point(&self) -> PhpArray {
        const NAMES: [&str; 5] = ["jsonld", "jsonhal", "halforms", "jsonapi", "html"];
        self.docs
            .iter()
            .filter(|(name, _)| NAMES.contains(&config::key(name).as_str()))
            .map(|(name, types)| (name.clone(), types.clone()))
            .collect()
    }
}

/// `getFormats()`: a format without a MIME type is left out.
fn types(formats: &PhpArray) -> PhpArray {
    let mut found = PhpArray::new();
    for (format, value) in formats {
        let types = config::at(value, "mime_types").as_array();
        let types = PhpArray::list(types.into_iter().flat_map(PhpArray::values).cloned());
        if !types.is_empty() {
            found.insert(format.clone(), Value::Array(types));
        }
    }
    found
}
