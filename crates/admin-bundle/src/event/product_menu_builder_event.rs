//! `ProductMenuBuilderEvent`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/AdminBundle/Event/ProductMenuBuilderEvent.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\AdminBundle\Event\ProductMenuBuilderEvent";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Sylius\Bundle\UiBundle\Menu\Event\MenuBuilderEvent")
        .import(&[
            r"Knp\Menu\FactoryInterface",
            r"Knp\Menu\ItemInterface",
            r"Sylius\Component\Product\Model\ProductInterface",
        ])
        .property("private ProductInterface $product")
        .method(
            "__construct(\
                 FactoryInterface $factory, ItemInterface $menu, ProductInterface $product)",
            constructor,
        )
        .getter("getProduct(): ProductInterface", "product")
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("product", args[2].clone())?;
    let factory = &args[0];
    let menu = &args[1];
    this.call_of(
        r"Sylius\Bundle\UiBundle\Menu\Event\MenuBuilderEvent",
        "__construct",
        &[factory, menu],
    )?;
    Ok(Value::Null)
}
