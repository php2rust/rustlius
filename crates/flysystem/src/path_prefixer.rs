//! `PathPrefixer`.
//!
//! Upstream: league/flysystem/src/PathPrefixer.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"League\Flysystem\PathPrefixer";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .property("private string $prefix = ''")
        .property("private string $separator")
        .method(
            "__construct(string $prefix, string $separator = '/')",
            constructor,
        )
        .method("prefixPath(string $path): string", prefix_path)
        .method("stripPrefix(string $path): string", strip_prefix)
        .method(
            "stripDirectoryPrefix(string $path): string",
            strip_directory_prefix,
        )
        .method(
            "prefixDirectoryPath(string $path): string",
            prefix_directory_path,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("separator", args[1].clone())?;
    let prefix = &args[0];
    let separator = &args[1];
    this.set("prefix", php::rtrim(&[prefix, &Value::from(r"\/")])?)?;
    if !same(&this.get("prefix")?, &Value::from("")) || same(prefix, separator) {
        this.set("prefix", php::concat(&[&this.get("prefix")?, separator])?)?;
    }
    Ok(Value::Null)
}

/// `prefixPath()`.
fn prefix_path(this: &Value, args: &[Value]) -> Outcome {
    let path = &args[0];
    php::concat(&[
        &this.get("prefix")?,
        &php::ltrim(&[path, &Value::from(r"\/")])?,
    ])
}

/// `stripPrefix()`.
fn strip_prefix(this: &Value, args: &[Value]) -> Outcome {
    let path = &args[0];
    php::substr(&[path, &php::strlen(&[&this.get("prefix")?])?])
}

/// `stripDirectoryPrefix()`.
fn strip_directory_prefix(this: &Value, args: &[Value]) -> Outcome {
    let path = &args[0];
    php::rtrim(&[&this.call("stripPrefix", &[path])?, &Value::from(r"\/")])
}

/// `prefixDirectoryPath()`.
fn prefix_directory_path(this: &Value, args: &[Value]) -> Outcome {
    let path = &args[0];
    let prefixed_path = this.call("prefixPath", &[&php::rtrim(&[path, &Value::from(r"\/")])?])?;
    if same(&prefixed_path, &Value::from(""))
        || same(
            &php::substr(&[&prefixed_path, &Value::from(-1)])?,
            &this.get("separator")?,
        )
    {
        return Ok(prefixed_path);
    }
    php::concat(&[&prefixed_path, &this.get("separator")?])
}
