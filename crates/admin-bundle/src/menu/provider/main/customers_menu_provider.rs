//! `CustomersMenuProvider`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/AdminBundle/Menu/Provider/Main/CustomersMenuProvider.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\AdminBundle\Menu\Provider\Main\CustomersMenuProvider";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Bundle\AdminBundle\Menu\Provider\MenuProviderInterface"])
        .import(&[r"Knp\Menu\ItemInterface"])
        .method("__invoke(ItemInterface $menu): void", invoke)
        .register();
}

/// `__invoke()`.
fn invoke(_: &Value, args: &[Value]) -> Outcome {
    let menu = &args[0];
    let customers = menu
        .call("addChild", &[&Value::from("customers")])?
        .call(
            "setLabel",
            &[&Value::from("sylius.menu.admin.main.customers.header")],
        )?
        .call(
            "setLabelAttribute",
            &[&Value::from("icon"), &Value::from("tabler:users")],
        )?
        .call(
            "setExtra",
            &[&Value::from("always_open"), &Value::from(true)],
        )?;
    customers.call("addChild", &[&Value::from("customers"), &Value::from(php_array!["route" => "sylius_admin_customer_index", "extras" => Value::from(php_array!["routes" => Value::from(php_array![Value::from(php_array!["route" => "sylius_admin_customer_create"]), Value::from(php_array!["route" => "sylius_admin_customer_update"]), Value::from(php_array!["route" => "sylius_admin_customer_show"])])])])])?.call("setLabel", &[&Value::from("sylius.menu.admin.main.customers.customers")])?.call("setLabelAttribute", &[&Value::from("icon"), &Value::from("tabler:users")])?;
    customers.call("addChild", &[&Value::from("groups"), &Value::from(php_array!["route" => "sylius_admin_customer_group_index", "extras" => Value::from(php_array!["routes" => Value::from(php_array![Value::from(php_array!["route" => "sylius_admin_customer_group_create"]), Value::from(php_array!["route" => "sylius_admin_customer_group_update"])])])])])?.call("setLabel", &[&Value::from("sylius.menu.admin.main.customers.groups")])?.call("setLabelAttribute", &[&Value::from("icon"), &Value::from("tabler:archive")])?;
    Ok(Value::Null)
}
