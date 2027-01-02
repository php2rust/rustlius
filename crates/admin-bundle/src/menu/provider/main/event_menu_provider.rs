//! `EventMenuProvider`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/AdminBundle/Menu/Provider/Main/EventMenuProvider.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\AdminBundle\Menu\Provider\Main\EventMenuProvider";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Bundle\AdminBundle\Menu\Provider\MenuProviderInterface"])
        .import(&[
            r"Knp\Menu\FactoryInterface",
            r"Knp\Menu\ItemInterface",
            r"Symfony\Component\EventDispatcher\EventDispatcherInterface",
        ])
        .property("private FactoryInterface $factory")
        .property("private EventDispatcherInterface $eventDispatcher")
        .method(
            "__construct(FactoryInterface $factory, EventDispatcherInterface $eventDispatcher)",
            constructor,
        )
        .method("__invoke(ItemInterface $menu): void", invoke)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("factory", args[0].clone())?;
    this.set("eventDispatcher", args[1].clone())?;
    Ok(Value::Null)
}

/// `__invoke()`.
fn invoke(this: &Value, args: &[Value]) -> Outcome {
    let menu = &args[0];
    this.get("eventDispatcher")?.call(
        "dispatch",
        &[
            &construct(
                r"Sylius\Bundle\UiBundle\Menu\Event\MenuBuilderEvent",
                &[&this.get("factory")?, menu],
            )?,
            &Value::from("sylius.menu.admin.main"),
        ],
    )?;
    Ok(Value::Null)
}
