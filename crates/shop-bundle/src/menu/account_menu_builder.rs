//! `AccountMenuBuilder`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ShopBundle/Menu/AccountMenuBuilder.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\ShopBundle\Menu\AccountMenuBuilder";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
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
        .method("createMenu(array $options): ItemInterface", create_menu)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("factory", args[0].clone())?;
    this.set("eventDispatcher", args[1].clone())?;
    Ok(Value::Null)
}

/// `createMenu()`.
fn create_menu(this: &Value, _: &[Value]) -> Outcome {
    let menu = this
        .get("factory")?
        .call("createItem", &[&Value::from("root")])?;
    menu.call(
        "setLabel",
        &[&Value::from("sylius.menu.shop.account.header")],
    )?;
    menu.call(
        "addChild",
        &[
            &Value::from("dashboard"),
            &Value::from(php_array!["route" => "sylius_shop_account_dashboard"]),
        ],
    )?
    .call(
        "setLabel",
        &[&Value::from("sylius.menu.shop.account.dashboard")],
    )?
    .call(
        "setLabelAttribute",
        &[&Value::from("icon"), &Value::from("tabler:home")],
    )?;
    menu.call(
        "addChild",
        &[
            &Value::from("personal_information"),
            &Value::from(php_array!["route" => "sylius_shop_account_profile_update"]),
        ],
    )?
    .call(
        "setLabel",
        &[&Value::from(
            "sylius.menu.shop.account.personal_information",
        )],
    )?
    .call(
        "setLabelAttribute",
        &[&Value::from("icon"), &Value::from("tabler:user")],
    )?;
    menu.call(
        "addChild",
        &[
            &Value::from("change_password"),
            &Value::from(php_array!["route" => "sylius_shop_account_change_password"]),
        ],
    )?
    .call(
        "setLabel",
        &[&Value::from("sylius.menu.shop.account.change_password")],
    )?
    .call(
        "setLabelAttribute",
        &[&Value::from("icon"), &Value::from("tabler:lock")],
    )?;
    menu.call(
        "addChild",
        &[
            &Value::from("address_book"),
            &Value::from(php_array!["route" => "sylius_shop_account_address_book_index"]),
        ],
    )?
    .call(
        "setLabel",
        &[&Value::from("sylius.menu.shop.account.address_book")],
    )?
    .call(
        "setLabelAttribute",
        &[&Value::from("icon"), &Value::from("tabler:book")],
    )?;
    menu.call(
        "addChild",
        &[
            &Value::from("order_history"),
            &Value::from(php_array!["route" => "sylius_shop_account_order_index"]),
        ],
    )?
    .call(
        "setLabel",
        &[&Value::from("sylius.menu.shop.account.order_history")],
    )?
    .call(
        "setLabelAttribute",
        &[&Value::from("icon"), &Value::from("tabler:shopping-cart")],
    )?;
    this.get("eventDispatcher")?.call(
        "dispatch",
        &[
            &construct(
                r"Sylius\Bundle\UiBundle\Menu\Event\MenuBuilderEvent",
                &[&this.get("factory")?, &menu],
            )?,
            &Value::from("sylius.menu.shop.account"),
        ],
    )?;
    Ok(menu)
}
