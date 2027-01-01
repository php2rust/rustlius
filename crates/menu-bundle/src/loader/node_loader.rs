//! `NodeLoader`.
//!
//! Upstream: knplabs/knp-menu/src/Knp/Menu/Loader/NodeLoader.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Knp\Menu\Loader\NodeLoader";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Knp\Menu\Loader\LoaderInterface"])
        .import(&[r"Knp\Menu\FactoryInterface", r"Knp\Menu\ItemInterface"])
        .property("private FactoryInterface $factory")
        .method("__construct(FactoryInterface $factory)", constructor)
        .method("load($data): ItemInterface", load)
        .method("supports($data): bool", supports)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("factory", args[0].clone())?;
    Ok(Value::Null)
}

/// `load()`.
fn load(this: &Value, args: &[Value]) -> Outcome {
    let data = &args[0];
    if !data.is_a(r"Knp\Menu\NodeInterface") {
        return Err(php::exception(
            "InvalidArgumentException",
            &[&php::sprintf(&[
                &Value::from(r"Unsupported data. Expected Knp\Menu\NodeInterface but got %s"),
                &php::get_debug_type(&[data])?,
            ])?],
        )?);
    }
    let item = this.get("factory")?.call(
        "createItem",
        &[&data.call("getName", &[])?, &data.call("getOptions", &[])?],
    )?;
    for (_, child_node) in data.call("getChildren", &[])?.pairs()? {
        item.call("addChild", &[&this.call("load", &[&child_node])?])?;
    }
    Ok(item)
}

/// `supports()`.
fn supports(_: &Value, args: &[Value]) -> Outcome {
    let data = &args[0];
    Ok(Value::from(data.is_a(r"Knp\Menu\NodeInterface")))
}
