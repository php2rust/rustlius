//! `CompositeMenuBuilder`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/AdminBundle/Menu/CompositeMenuBuilder.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\AdminBundle\Menu\CompositeMenuBuilder";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Bundle\AdminBundle\Menu\MenuBuilderInterface"])
        .import(&[r"Knp\Menu\FactoryInterface", r"Knp\Menu\ItemInterface"])
        .property("private FactoryInterface $factory")
        .property("private iterable $providers")
        .method(
            "__construct(FactoryInterface $factory, iterable $providers)",
            constructor,
        )
        .method("createMenu(array $options): ItemInterface", create_menu)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("factory", args[0].clone())?;
    this.set("providers", args[1].clone())?;
    assert::all_implements_interface(&[
        &this.get("providers")?,
        &Value::from(r"Sylius\Bundle\AdminBundle\Menu\Provider\MenuProviderInterface"),
    ])?;
    Ok(Value::Null)
}

/// `createMenu()`.
fn create_menu(this: &Value, _: &[Value]) -> Outcome {
    let menu = this
        .get("factory")?
        .call("createItem", &[&Value::from("root")])?;
    for (_, section) in this.get("providers")?.pairs()? {
        section.run(&[&menu])?;
    }
    Ok(menu)
}
