//! `FilterEvent`.
//!
//! Upstream: liip/imagine-bundle/Events/FilterEvent.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Liip\ImagineBundle\Events\FilterEvent";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Symfony\Contracts\EventDispatcher\Event")
        .property("private $name")
        .property("private $options")
        .method("__construct(string $name, array $options)", constructor)
        .getter("getName(): string", "name")
        .getter("getOptions(): array", "options")
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    let name = &args[0];
    let options = &args[1];
    this.set("name", name.clone())?;
    this.set("options", options.clone())?;
    Ok(Value::Null)
}
