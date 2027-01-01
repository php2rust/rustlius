//! `ArrayAccessProvider`.
//!
//! Upstream: knplabs/knp-menu/src/Knp/Menu/Renderer/ArrayAccessProvider.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Knp\Menu\Renderer\ArrayAccessProvider";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Knp\Menu\Renderer\RendererProviderInterface"])
        .import(&["ArrayAccess"])
        .property("private ArrayAccess $registry")
        .property("private string $defaultRenderer")
        .property("private array $rendererIds")
        .method(
            "__construct(ArrayAccess $registry, string $defaultRenderer, array $rendererIds)",
            constructor,
        )
        .method("get(?string $name = null): RendererInterface", get)
        .method("has(string $name): bool", has)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("registry", args[0].clone())?;
    this.set("defaultRenderer", args[1].clone())?;
    this.set("rendererIds", args[2].clone())?;
    Ok(Value::Null)
}

/// `get()`.
fn get(this: &Value, args: &[Value]) -> Outcome {
    let mut name = args[0].clone();
    if name.is_null() {
        name = this.get("defaultRenderer")?;
    }
    if !this.get("rendererIds")?.has_item(&name)?
        || this
            .get("registry")?
            .item(&this.get("rendererIds")?.item(&name)?)?
            .is_null()
    {
        return Err(php::exception(
            "InvalidArgumentException",
            &[&php::sprintf(&[
                &Value::from("The renderer \"%s\" is not defined."),
                &name,
            ])?],
        )?);
    }
    this.get("registry")?
        .item(&this.get("rendererIds")?.item(&name)?)
}

/// `has()`.
fn has(this: &Value, args: &[Value]) -> Outcome {
    let name = &args[0];
    Ok(Value::from(this.get("rendererIds")?.has_item(name)?))
}
