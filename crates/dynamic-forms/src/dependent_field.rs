//! `DependentField`: the field that a callback adds, or not.
//!
//! Upstream: symfonycasts/dynamic-forms src/DependentField.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Symfonycasts\DynamicForms\DependentField";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .property("private ?string $type = null")
        .property("private array $options = []")
        .property("private bool $shouldBeAdded = false")
        .method(
            "add(?string $type = null, array $options = []): static",
            add,
        )
        .getter("getType(): ?string", "type")
        .getter("getOptions(): array", "options")
        .getter("shouldBeAdded(): bool", "shouldBeAdded")
        .register();
}

/// `add()`.
fn add(this: &Value, args: &[Value]) -> Outcome {
    this.set("type", args[0].clone())?;
    this.set("options", args[1].clone())?;
    this.set("shouldBeAdded", true)?;
    Ok(this.clone())
}
