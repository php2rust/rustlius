//! `OrderShowMenuBuilderEvent`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/AdminBundle/Event/OrderShowMenuBuilderEvent.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\AdminBundle\Event\OrderShowMenuBuilderEvent";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Sylius\Bundle\UiBundle\Menu\Event\MenuBuilderEvent")
        .import(&[
            r"Knp\Menu\FactoryInterface",
            r"Knp\Menu\ItemInterface",
            r"Sylius\Abstraction\StateMachine\StateMachineInterface",
            r"Sylius\Component\Core\Model\OrderInterface",
        ])
        .property("private OrderInterface $order")
        .property("private StateMachineInterface $stateMachine")
        .method(
            "__construct(\
                 FactoryInterface $factory, ItemInterface $menu, OrderInterface $order, \
                 StateMachineInterface $stateMachine)",
            constructor,
        )
        .getter("getOrder(): OrderInterface", "order")
        .getter("getStateMachine(): StateMachineInterface", "stateMachine")
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("order", args[2].clone())?;
    this.set("stateMachine", args[3].clone())?;
    let factory = &args[0];
    let menu = &args[1];
    this.call_of(
        r"Sylius\Bundle\UiBundle\Menu\Event\MenuBuilderEvent",
        "__construct",
        &[factory, menu],
    )?;
    Ok(Value::Null)
}
