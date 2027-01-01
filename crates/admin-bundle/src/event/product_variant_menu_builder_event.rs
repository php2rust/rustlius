//! `ProductVariantMenuBuilderEvent`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/AdminBundle/Event/ProductVariantMenuBuilderEvent.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\AdminBundle\Event\ProductVariantMenuBuilderEvent";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Sylius\Bundle\UiBundle\Menu\Event\MenuBuilderEvent")
        .import(&[
            r"Knp\Menu\FactoryInterface",
            r"Knp\Menu\ItemInterface",
            r"Sylius\Component\Core\Model\ProductVariantInterface",
        ])
        .property("private ProductVariantInterface $productVariant")
        .method(
            "__construct(\
                 FactoryInterface $factory, ItemInterface $menu, ProductVariantInterface \
                 $productVariant)",
            constructor,
        )
        .getter(
            "getProductVariant(): ProductVariantInterface",
            "productVariant",
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("productVariant", args[2].clone())?;
    let factory = &args[0];
    let menu = &args[1];
    this.call_of(
        r"Sylius\Bundle\UiBundle\Menu\Event\MenuBuilderEvent",
        "__construct",
        &[factory, menu],
    )?;
    Ok(Value::Null)
}
