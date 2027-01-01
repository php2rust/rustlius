//! `LiipImageFiltersProvider`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ApiBundle/Provider/LiipImageFiltersProvider.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\ApiBundle\Provider\LiipImageFiltersProvider";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Bundle\ApiBundle\Provider\ImageFiltersProviderInterface"])
        .property("private array $filters")
        .method("__construct(array $filters)", constructor)
        .getter("getFilters(): array", "filters")
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    let filters = &args[0];
    this.set("filters", php::array_keys(&[filters])?)?;
    Ok(Value::Null)
}
