//! `OfficialSupportMenuProvider`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/AdminBundle/Menu/Provider/Main/OfficialSupportMenuProvider.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\AdminBundle\Menu\Provider\Main\OfficialSupportMenuProvider";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Bundle\AdminBundle\Menu\Provider\MenuProviderInterface"])
        .import(&[r"Knp\Menu\ItemInterface"])
        .method("__invoke(ItemInterface $menu): void", invoke)
        .register();
}

/// `__invoke()`.
#[expect(clippy::too_many_lines, reason = "one method of PHP")]
fn invoke(_: &Value, args: &[Value]) -> Outcome {
    let menu = &args[0];
    let official_support = menu
        .call("addChild", &[&Value::from("official_support")])?
        .call(
            "setLabel",
            &[&Value::from(
                "sylius.menu.admin.main.official_support.header",
            )],
        )?
        .call(
            "setLabelAttribute",
            &[&Value::from("icon"), &Value::from("tabler:info-circle")],
        )?;
    official_support
        .call("addChild", &[&Value::from("sylius_plus")])?
        .call("setUri", &[&Value::from("https://sylius.com/plus/")])?
        .call(
            "setLinkAttribute",
            &[&Value::from("target"), &Value::from("_blank")],
        )?
        .call(
            "setLabel",
            &[&Value::from(
                "sylius.menu.admin.main.official_support.sylius_plus",
            )],
        )?
        .call(
            "setLabelAttribute",
            &[&Value::from("icon"), &Value::from("tabler:plus")],
        )?;
    official_support
        .call("addChild", &[&Value::from("browse_plugins")])?
        .call("setUri", &[&Value::from("https://store.sylius.com/")])?
        .call(
            "setLinkAttribute",
            &[&Value::from("target"), &Value::from("_blank")],
        )?
        .call(
            "setLabel",
            &[&Value::from(
                "sylius.menu.admin.main.official_support.browse_plugins",
            )],
        )?
        .call(
            "setLabelAttribute",
            &[&Value::from("icon"), &Value::from("tabler:plug")],
        )?;
    official_support
        .call("addChild", &[&Value::from("professional_services")])?
        .call("setUri", &[&Value::from("https://sylius.com/services/")])?
        .call(
            "setLinkAttribute",
            &[&Value::from("target"), &Value::from("_blank")],
        )?
        .call(
            "setLabel",
            &[&Value::from(
                "sylius.menu.admin.main.official_support.professional_services",
            )],
        )?
        .call(
            "setLabelAttribute",
            &[&Value::from("icon"), &Value::from("tabler:settings-2")],
        )?;
    official_support
        .call("addChild", &[&Value::from("find_a_partner")])?
        .call(
            "setUri",
            &[&Value::from("https://sylius.com/find-a-partner/")],
        )?
        .call(
            "setLinkAttribute",
            &[&Value::from("target"), &Value::from("_blank")],
        )?
        .call(
            "setLabel",
            &[&Value::from(
                "sylius.menu.admin.main.official_support.find_a_partner",
            )],
        )?
        .call(
            "setLabelAttribute",
            &[&Value::from("icon"), &Value::from("tabler:heart-handshake")],
        )?;
    official_support
        .call("addChild", &[&Value::from("sylius_certification")])?
        .call(
            "setUri",
            &[&Value::from("https://sylius.com/certification/")],
        )?
        .call(
            "setLinkAttribute",
            &[&Value::from("target"), &Value::from("_blank")],
        )?
        .call(
            "setLabel",
            &[&Value::from(
                "sylius.menu.admin.main.official_support.sylius_certification",
            )],
        )?
        .call(
            "setLabelAttribute",
            &[&Value::from("icon"), &Value::from("tabler:certificate")],
        )?;
    Ok(Value::Null)
}
