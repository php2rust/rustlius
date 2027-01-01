//! `StateMachineExtension`.
//!
//! Upstream: sylius/sylius src/Sylius/Abstraction/StateMachine/src/Twig/StateMachineExtension.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Abstraction\StateMachine\Twig\StateMachineExtension";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Twig\Extension\AbstractExtension")
        .import(&[r"Sylius\Abstraction\StateMachine\StateMachineInterface"])
        .property("private readonly StateMachineInterface $stateMachine")
        .method(
            "__construct(StateMachineInterface $stateMachine)",
            constructor,
        )
        .method("getFunctions(): array", get_functions)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("stateMachine", args[0].clone())?;
    Ok(Value::Null)
}

/// `getFunctions()`.
fn get_functions(this: &Value, _: &[Value]) -> Outcome {
    Ok(Value::from(php_array![
        construct(
            r"Twig\TwigFunction",
            &[
                &Value::from("sylius_sm_can"),
                &php::bound(&this.get("stateMachine")?, "can")
            ]
        )?,
        construct(
            r"Twig\TwigFunction",
            &[
                &Value::from("sylius_sm_transitions"),
                &php::bound(&this.get("stateMachine")?, "getEnabledTransitions")
            ]
        )?
    ]))
}
