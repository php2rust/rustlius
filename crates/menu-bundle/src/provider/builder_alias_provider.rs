//! `BuilderAliasProvider`.
//!
//! Upstream: knplabs/knp-menu-bundle/src/Provider/BuilderAliasProvider.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Knp\Bundle\MenuBundle\Provider\BuilderAliasProvider";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Knp\Menu\Provider\MenuProviderInterface"])
        .import(&[
            r"Knp\Menu\FactoryInterface",
            r"Knp\Menu\ItemInterface",
            r"Symfony\Component\DependencyInjection\ContainerInterface",
            r"Symfony\Component\HttpKernel\KernelInterface",
        ])
        .property("private array $builders = []")
        .property("private KernelInterface $kernel")
        .property("private ContainerInterface $container")
        .property("private FactoryInterface $menuFactory")
        .method(
            "__construct(\
                 KernelInterface $kernel, ContainerInterface $container, FactoryInterface \
                 $menuFactory)",
            constructor,
        )
        .method("get(string $name, array $options = []): ItemInterface", get)
        .method("has(string $name, array $options = []): bool", has)
        .method(
            "private getBuilder(string $bundleName, string $className): object",
            get_builder,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("kernel", args[0].clone())?;
    this.set("container", args[1].clone())?;
    this.set("menuFactory", args[2].clone())?;
    Ok(Value::Null)
}

/// `get()`.
fn get(this: &Value, args: &[Value]) -> Outcome {
    let name = &args[0];
    let options = &args[1];
    if !this.call("has", &[name])?.is_truthy() {
        return Err(php::exception(
            "InvalidArgumentException",
            &[&php::sprintf(&[
                &Value::from(
                    "Invalid pattern passed to AliasProvider - expected \"bundle:class:method\", \
                 got \"%s\".",
                ),
                name,
            ])?],
        )?);
    }
    let list = php::explode(&[&Value::from(":"), name])?;
    let bundle_name = list.item(&Value::from(0))?;
    let class_name = list.item(&Value::from(1))?;
    let method_name = list.item(&Value::from(2))?;
    let builder = this.call("getBuilder", &[&bundle_name, &class_name])?;
    if !php::method_exists(&[&builder, &method_name])?.is_truthy() {
        return Err(php::exception(
            "InvalidArgumentException",
            &[&php::sprintf(&[
                &Value::from(
                    "Method \"%s\" was not found on class \"%s\" when rendering the \"%s\" menu.",
                ),
                &method_name,
                &class_name,
                name,
            ])?],
        )?);
    }
    let menu = builder.call(&method_name.text()?, &[&this.get("menuFactory")?, options])?;
    if !menu.is_a(r"Knp\Menu\ItemInterface") {
        return Err(php::exception(
            "InvalidArgumentException",
            &[&php::sprintf(&[
                &Value::from(
                    "Method \"%s\" did not return an ItemInterface menu object for menu \"%s\"",
                ),
                &method_name,
                name,
            ])?],
        )?);
    }
    Ok(menu)
}

/// `has()`.
fn has(_: &Value, args: &[Value]) -> Outcome {
    let name = &args[0];
    Ok(Value::from(same(
        &Value::from(2),
        &php::substr_count(&[name, &Value::from(":")])?,
    )))
}

/// `getBuilder()`.
fn get_builder(this: &Value, args: &[Value]) -> Outcome {
    let bundle_name = &args[0];
    let class_name = &args[1];
    let name = php::sprintf(&[&Value::from("%s:%s"), bundle_name, class_name])?;
    if !this.get("builders")?.has_item(&name)? {
        let bundle = this.get("kernel")?.call("getBundle", &[bundle_name])?;
        let try_ = php::concat(&[
            &bundle.call("getNamespace", &[])?,
            &Value::from(r"\Menu\"),
            class_name,
        ])?;
        if !php::class_exists(&[&try_])?.is_truthy() {
            return Err(php::exception(
                "InvalidArgumentException",
                &[&php::sprintf(&[
                    &Value::from("Unable to find menu builder \"%s\" in bundle %s."),
                    &try_,
                    &name,
                ])?],
            )?);
        }
        let builder = construct(&try_.text()?, &[])?;
        if builder.is_a(r"Symfony\Component\DependencyInjection\ContainerAwareInterface") {
            builder.call("setContainer", &[&this.get("container")?])?;
        }
        this.assign_item("builders", &[Some(name.clone())], builder.clone())?;
    }
    this.get("builders")?.item(&name)
}
