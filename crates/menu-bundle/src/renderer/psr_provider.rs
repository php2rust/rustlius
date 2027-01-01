//! `PsrProvider`.
//!
//! Upstream: knplabs/knp-menu/src/Knp/Menu/Renderer/PsrProvider.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Knp\Menu\Renderer\PsrProvider";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Knp\Menu\Renderer\RendererProviderInterface"])
        .import(&[r"Psr\Container\ContainerInterface"])
        .property("private ContainerInterface $container")
        .property("private string $defaultRenderer")
        .method(
            "__construct(ContainerInterface $container, string $defaultRenderer)",
            constructor,
        )
        .method("get(?string $name = null): RendererInterface", get)
        .method("has(string $name): bool", has)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("container", args[0].clone())?;
    this.set("defaultRenderer", args[1].clone())?;
    Ok(Value::Null)
}

/// `get()`.
fn get(this: &Value, args: &[Value]) -> Outcome {
    let mut name = args[0].clone();
    if name.is_null() {
        name = this.get("defaultRenderer")?;
    }
    if !this.get("container")?.call("has", &[&name])?.is_truthy() {
        return Err(php::exception(
            "InvalidArgumentException",
            &[&php::sprintf(&[
                &Value::from("The renderer \"%s\" is not defined."),
                &name,
            ])?],
        )?);
    }
    this.get("container")?.call("get", &[&name])
}

/// `has()`.
fn has(this: &Value, args: &[Value]) -> Outcome {
    let name = &args[0];
    this.get("container")?.call("has", &[name])
}
