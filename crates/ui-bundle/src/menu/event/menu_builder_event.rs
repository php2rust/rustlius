//! `MenuBuilderEvent`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/UiBundle/Menu/Event/MenuBuilderEvent.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\UiBundle\Menu\Event\MenuBuilderEvent";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Symfony\Contracts\EventDispatcher\Event")
        .import(&[r"Knp\Menu\FactoryInterface", r"Knp\Menu\ItemInterface"])
        .property("private FactoryInterface $factory")
        .property("private ItemInterface $menu")
        .method(
            "__construct(FactoryInterface $factory, ItemInterface $menu)",
            constructor,
        )
        .getter("getFactory(): FactoryInterface", "factory")
        .getter("getMenu(): ItemInterface", "menu")
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("factory", args[0].clone())?;
    this.set("menu", args[1].clone())?;
    Ok(Value::Null)
}
