//! `CacheStoreEvent`.
//!
//! Upstream: liip/imagine-bundle/Events/CacheStoreEvent.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Liip\ImagineBundle\Events\CacheStoreEvent";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Symfony\Contracts\EventDispatcher\Event")
        .import(&[r"Liip\ImagineBundle\Binary\BinaryInterface"])
        .property("private $binary")
        .property("private $path")
        .property("private $filter")
        .property("private $resolver")
        .method(
            "__construct(\
                 BinaryInterface $binary, string $path, string $filter, ?string $resolver = \
                 null)",
            constructor,
        )
        .getter("getBinary(): BinaryInterface", "binary")
        .getter("getPath(): string", "path")
        .getter("getFilter(): string", "filter")
        .getter("getResolver(): ?string", "resolver")
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    let binary = &args[0];
    let path = &args[1];
    let filter = &args[2];
    let resolver = &args[3];
    this.set("binary", binary.clone())?;
    this.set("path", path.clone())?;
    this.set("filter", filter.clone())?;
    this.set("resolver", resolver.clone())?;
    Ok(Value::Null)
}
