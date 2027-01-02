//! `SalesMenuProvider`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/AdminBundle/Menu/Provider/Main/SalesMenuProvider.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\AdminBundle\Menu\Provider\Main\SalesMenuProvider";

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
    let sales = menu
        .call("addChild", &[&Value::from("sales")])?
        .call(
            "setLabel",
            &[&Value::from("sylius.menu.admin.main.sales.header")],
        )?
        .call(
            "setLabelAttribute",
            &[&Value::from("icon"), &Value::from("tabler:shopping-bag")],
        )?
        .call(
            "setExtra",
            &[&Value::from("always_open"), &Value::from(true)],
        )?;
    sales.call("addChild", &[&Value::from("orders"), &Value::from(php_array!["route" => "sylius_admin_order_index", "extras" => Value::from(php_array!["routes" => Value::from(php_array![Value::from(php_array!["route" => "sylius_admin_order_update"]), Value::from(php_array!["route" => "sylius_admin_order_show"]), Value::from(php_array!["route" => "sylius_admin_order_history"])])])])])?.call("setLabel", &[&Value::from("sylius.menu.admin.main.sales.orders")])?.call("setLabelAttribute", &[&Value::from("icon"), &Value::from("tabler:shopping-cart")])?;
    sales
        .call(
            "addChild",
            &[
                &Value::from("payments"),
                &Value::from(php_array!["route" => "sylius_admin_payment_index"]),
            ],
        )?
        .call("setLabel", &[&Value::from("sylius.ui.payments")])?
        .call(
            "setLabelAttribute",
            &[&Value::from("icon"), &Value::from("tabler:credit-card-pay")],
        )?;
    sales.call("addChild", &[&Value::from("shipments"), &Value::from(php_array!["route" => "sylius_admin_shipment_index", "extras" => Value::from(php_array!["routes" => Value::from(php_array![Value::from(php_array!["route" => "sylius_admin_shipment_show"])])])])])?.call("setLabel", &[&Value::from("sylius.ui.shipments")])?.call("setLabelAttribute", &[&Value::from("icon"), &Value::from("tabler:truck")])?;
    Ok(Value::Null)
}
