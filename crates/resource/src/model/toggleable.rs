//! `ToggleableTrait`.
//!
//! Upstream: sylius/resource-bundle/src/Component/src/Model/ToggleableTrait.php

use php_class::prelude::*;

/// Adds the members of the trait.
pub fn toggleable(class: Class) -> Class {
    class
        .property("protected $enabled = true")
        .getter("isEnabled(): bool", "enabled")
        .method("setEnabled(?bool $enabled): void", set_enabled)
        .method("enable(): void", enable)
        .method("disable(): void", disable)
}

/// `setEnabled()`.
fn set_enabled(this: &Value, args: &[Value]) -> Outcome {
    let enabled = &args[0];
    this.set("enabled", Value::from(enabled.is_truthy()))?;
    Ok(Value::Null)
}

/// `enable()`.
fn enable(this: &Value, _: &[Value]) -> Outcome {
    this.set("enabled", Value::from(true))?;
    Ok(Value::Null)
}

/// `disable()`.
fn disable(this: &Value, _: &[Value]) -> Outcome {
    this.set("enabled", Value::from(false))?;
    Ok(Value::Null)
}
