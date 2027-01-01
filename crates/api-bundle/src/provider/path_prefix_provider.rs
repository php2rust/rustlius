//! `PathPrefixProvider`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ApiBundle/Provider/PathPrefixProvider.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\ApiBundle\Provider\PathPrefixProvider";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Bundle\ApiBundle\Provider\PathPrefixProviderInterface"])
        .property("private string $apiRoute")
        .property("private array $pathPrefixes")
        .method(
            "__construct(string $apiRoute, array $pathPrefixes)",
            constructor,
        )
        .method("getPathPrefix(string $path): ?string", get_path_prefix)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("apiRoute", args[0].clone())?;
    this.set("pathPrefixes", args[1].clone())?;
    Ok(Value::Null)
}

/// `getPathPrefix()`.
fn get_path_prefix(this: &Value, args: &[Value]) -> Outcome {
    let mut path = args[0].clone();
    path = php::rawurldecode(&[&path])?;
    if !php::str_contains(&[&path, &this.get("apiRoute")?])?.is_truthy() {
        return Ok(Value::Null);
    }
    let path_elements = php::array_values(&[&php::array_filter(&[&php::explode(&[
        &Value::from("/"),
        &php::str_replace(&[&this.get("apiRoute")?, &Value::from(""), &path])?,
    ])?])?])?;
    if same(&path_elements, &Value::from(PhpArray::new())) {
        return Ok(Value::Null);
    }
    if php::in_array(&[
        &path_elements.item(&Value::from(0))?,
        &this.get("pathPrefixes")?,
        &Value::from(true),
    ])?
    .is_truthy()
    {
        return path_elements.item(&Value::from(0));
    }
    Ok(Value::Null)
}
