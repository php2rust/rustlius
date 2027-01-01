//! `PathHelper`.
//!
//! Upstream: liip/imagine-bundle/Imagine/Cache/Helper/PathHelper.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Liip\ImagineBundle\Imagine\Cache\Helper\PathHelper";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .method(
            "static filePathToUrlPath(string $path): string",
            file_path_to_url_path,
        )
        .method(
            "static urlPathToFilePath(string $url): string",
            url_path_to_file_path,
        )
        .method(
            "static containsTraversal(string $path): bool",
            contains_traversal,
        )
        .register();
}

/// `filePathToUrlPath()`.
fn file_path_to_url_path(_: &Value, args: &[Value]) -> Outcome {
    let path = &args[0];
    php::implode(&[
        &Value::from("/"),
        &php::array_map(&[
            &Value::from("rawurlencode"),
            &php::explode(&[&Value::from("/"), path])?,
        ])?,
    ])
}

/// `urlPathToFilePath()`.
fn url_path_to_file_path(_: &Value, args: &[Value]) -> Outcome {
    let url = &args[0];
    php::rawurldecode(&[url])
}

/// `containsTraversal()`.
fn contains_traversal(_: &Value, args: &[Value]) -> Outcome {
    let path = &args[0];
    php::in_array(&[
        &Value::from(".."),
        &php::preg_split(&[&Value::from(r"{[/\\]}"), path])?,
        &Value::from(true),
    ])
}
