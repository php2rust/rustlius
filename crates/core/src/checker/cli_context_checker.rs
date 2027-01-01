//! `CLIContextChecker`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Core/Checker/CLIContextChecker.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Core\Checker\CLIContextChecker";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Component\Core\Checker\CLIContextCheckerInterface"])
        .import(&[r"Symfony\Component\HttpFoundation\RequestStack"])
        .property("private RequestStack $requestStack")
        .method("__construct(RequestStack $requestStack)", constructor)
        .method("isExecutedFromCLI(): bool", is_executed_from_cli)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("requestStack", args[0].clone())?;
    Ok(Value::Null)
}

/// `isExecutedFromCLI()`.
fn is_executed_from_cli(this: &Value, _: &[Value]) -> Outcome {
    Ok(Value::from(
        this.get("requestStack")?
            .call("getCurrentRequest", &[])?
            .is_null(),
    ))
}
