//! `CacheResolveEvent`.
//!
//! Upstream: liip/imagine-bundle/Events/CacheResolveEvent.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Liip\ImagineBundle\Events\CacheResolveEvent";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Symfony\Contracts\EventDispatcher\Event")
        .property("protected $path")
        .property("protected $filter")
        .property("protected $url")
        .method("__construct($path, $filter, $url = null)", constructor)
        .setter("setPath($path): void", "path")
        .getter("getPath()", "path")
        .setter("setFilter($filter): void", "filter")
        .getter("getFilter()", "filter")
        .setter("setUrl($url): void", "url")
        .getter("getUrl()", "url")
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    let path = &args[0];
    let filter = &args[1];
    let url = &args[2];
    this.set("path", path.clone())?;
    this.set("filter", filter.clone())?;
    this.set("url", url.clone())?;
    Ok(Value::Null)
}
