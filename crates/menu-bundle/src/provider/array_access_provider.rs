//! `ArrayAccessProvider`.
//!
//! Upstream: knplabs/knp-menu/src/Knp/Menu/Provider/ArrayAccessProvider.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Knp\Menu\Provider\ArrayAccessProvider";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Knp\Menu\Provider\MenuProviderInterface"])
        .import(&["ArrayAccess", r"Knp\Menu\ItemInterface"])
        .property("private ArrayAccess $registry")
        .property("private array $menuIds")
        .method(
            "__construct(ArrayAccess $registry, array $menuIds = [])",
            constructor,
        )
        .method("get(string $name, array $options = []): ItemInterface", get)
        .method("has(string $name, array $options = []): bool", has)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("registry", args[0].clone())?;
    this.set("menuIds", args[1].clone())?;
    Ok(Value::Null)
}

/// `get()`.
fn get(this: &Value, args: &[Value]) -> Outcome {
    let name = &args[0];
    let options = &args[1];
    if !this.get("menuIds")?.has_item(name)? {
        return Err(php::exception(
            "InvalidArgumentException",
            &[&php::sprintf(&[
                &Value::from("The menu \"%s\" is not defined."),
                name,
            ])?],
        )?);
    }
    let mut menu = this
        .get("registry")?
        .item(&this.get("menuIds")?.item(name)?)?;
    if php::is_callable(&[&menu])?.is_truthy() {
        menu = menu.run(&[options, &this.get("registry")?])?;
    }
    Ok(menu)
}

/// `has()`.
fn has(this: &Value, args: &[Value]) -> Outcome {
    let name = &args[0];
    Ok(Value::from(this.get("menuIds")?.has_item(name)?))
}
