//! `FilterConfiguration`.
//!
//! Upstream: liip/imagine-bundle/Imagine/Filter/FilterConfiguration.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Liip\ImagineBundle\Imagine\Filter\FilterConfiguration";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .property("protected $filters = []")
        .setter("__construct(array $filters = [])", "filters")
        .method("get($filter)", get)
        .method("set($filter, array $config): void", set)
        .getter("all()", "filters")
        .register();
}

/// `get()`.
fn get(this: &Value, args: &[Value]) -> Outcome {
    let filter = &args[0];
    if same(
        &Value::from(false),
        &php::array_key_exists(&[filter, &this.get("filters")?])?,
    ) {
        return Err(php::exception(
            r"Liip\ImagineBundle\Exception\Imagine\Filter\NonExistingFilterException",
            &[&php::sprintf(&[
                &Value::from("Could not find configuration for a filter: %s"),
                filter,
            ])?],
        )?);
    }
    this.get("filters")?.item(filter)
}

/// `set()`.
fn set(this: &Value, args: &[Value]) -> Outcome {
    let filter = &args[0];
    let config = &args[1];
    this.assign_item("filters", &[Some(filter.clone())], config.clone())?;
    Ok(Value::Null)
}
