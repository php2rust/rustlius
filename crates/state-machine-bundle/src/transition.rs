//! `Transition`.
//!
//! Upstream: sylius/sylius src/Sylius/Abstraction/StateMachine/src/Transition.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Abstraction\StateMachine\Transition";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Abstraction\StateMachine\TransitionInterface"])
        .property("private string $name")
        .property("private ?array $froms")
        .property("private ?array $tos")
        .method(
            "__construct(string $name, ?array $froms, ?array $tos)",
            constructor,
        )
        .getter("getName(): string", "name")
        .getter("getFroms(): ?array", "froms")
        .getter("getTos(): ?array", "tos")
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("name", args[0].clone())?;
    this.set("froms", args[1].clone())?;
    this.set("tos", args[2].clone())?;
    Ok(Value::Null)
}
