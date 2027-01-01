//! `CacheRemoveEvent`.
//!
//! Upstream: liip/imagine-bundle/Events/CacheRemoveEvent.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Liip\ImagineBundle\Events\CacheRemoveEvent";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Symfony\Contracts\EventDispatcher\Event")
        .property("private $paths")
        .property("private $filters")
        .method("__construct(array $paths, array $filters)", constructor)
        .getter("getPaths(): array", "paths")
        .getter("getFilters(): array", "filters")
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    let paths = &args[0];
    let filters = &args[1];
    this.set("paths", paths.clone())?;
    this.set("filters", filters.clone())?;
    Ok(Value::Null)
}
