//! `MenuFactory`.
//!
//! Upstream: knplabs/knp-menu/src/Knp/Menu/MenuFactory.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Knp\Menu\MenuFactory";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Knp\Menu\FactoryInterface"])
        .import(&[r"Knp\Menu\Factory\ExtensionInterface"])
        .property("private array $extensions = []")
        .property("private ?array $sorted = null")
        .method("__construct()", constructor)
        .method(
            "createItem(string $name, array $options = []): ItemInterface",
            create_item,
        )
        .method(
            "addExtension(ExtensionInterface $extension, int $priority = 0): void",
            add_extension,
        )
        .method("private getExtensions(): array", get_extensions)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, _: &[Value]) -> Outcome {
    this.call(
        "addExtension",
        &[
            &construct(r"Knp\Menu\Factory\CoreExtension", &[])?,
            &Value::from(-10),
        ],
    )?;
    Ok(Value::Null)
}

/// `createItem()`.
fn create_item(this: &Value, args: &[Value]) -> Outcome {
    let name = &args[0];
    let mut options = args[1].clone();
    for (_, extension) in this.call("getExtensions", &[])?.pairs()? {
        options = extension.call("buildOptions", &[&options])?;
    }
    let item = construct(r"Knp\Menu\MenuItem", &[name, this])?;
    for (_, extension) in this.call("getExtensions", &[])?.pairs()? {
        extension.call("buildItem", &[&item, &options])?;
    }
    Ok(item)
}

/// `addExtension()`.
fn add_extension(this: &Value, args: &[Value]) -> Outcome {
    let extension = &args[0];
    let priority = &args[1];
    this.assign_item(
        "extensions",
        &[Some(priority.clone()), None],
        extension.clone(),
    )?;
    this.set("sorted", Value::Null)?;
    Ok(Value::Null)
}

/// `getExtensions()`.
fn get_extensions(this: &Value, _: &[Value]) -> Outcome {
    if this.get("sorted")?.is_null() {
        {
            let mut list = this.get("extensions")?;
            let result = php::krsort(&mut list, &[])?;
            this.set("extensions", list)?;
            result
        };
        this.set(
            "sorted",
            if !this.get("extensions")?.is_truthy() {
                Value::from(PhpArray::new())
            } else {
                php::array_merge(
                    &php::values(&this.get("extensions")?)?
                        .iter()
                        .collect::<Vec<_>>(),
                )?
            },
        )?;
    }
    this.get("sorted")
}
