//! `DashboardMenuProvider`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/AdminBundle/Menu/Provider/Main/DashboardMenuProvider.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\AdminBundle\Menu\Provider\Main\DashboardMenuProvider";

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
    menu.call(
        "addChild",
        &[
            &Value::from("dashboard"),
            &Value::from(php_array!["route" => "sylius_admin_dashboard"]),
        ],
    )?
    .call("setLabel", &[&Value::from("sylius.ui.dashboard")])?
    .call(
        "setLabelAttribute",
        &[&Value::from("icon"), &Value::from("tabler:dashboard")],
    )?;
    Ok(Value::Null)
}
