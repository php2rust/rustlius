//! `AdministrationMenuProvider`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/AdminBundle/Menu/Provider/Main/AdministrationMenuProvider.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\AdminBundle\Menu\Provider\Main\AdministrationMenuProvider";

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
    let administration = menu
        .call("addChild", &[&Value::from("sylius.ui.administration")])?
        .call("setLabel", &[&Value::from("sylius.ui.administration")])?
        .call(
            "setLabelAttribute",
            &[&Value::from("icon"), &Value::from("tabler:lock")],
        )?;
    administration.call("addChild", &[&Value::from("roles")])?.call("setUri", &[&Value::from("https://sylius.com/plus/?utm_source=product&utm_medium=placeholder&utm_campaign=rbac-placeholder")])?.call("setLinkAttribute", &[&Value::from("target"), &Value::from("_blank")])?.call("setLabel", &[&Value::from("sylius.ui.roles")])?.call("setExtra", &[&Value::from("plus_logo"), &Value::from(true)])?;
    Ok(Value::Null)
}
