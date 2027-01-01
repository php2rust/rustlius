//! `Event`, the parent of the events.
//!
//! Upstream: symfony/event-dispatcher-contracts Event.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Symfony\Contracts\EventDispatcher\Event";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Psr\EventDispatcher\StoppableEventInterface"])
        .property("private bool $propagationStopped = false")
        .getter("isPropagationStopped(): bool", "propagationStopped")
        .method("stopPropagation(): void", |this, _| {
            this.set("propagationStopped", Value::from(true))?;
            Ok(Value::Null)
        })
        .register();
}
