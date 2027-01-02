//! `ConfigurationMenuProvider`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/AdminBundle/Menu/Provider/Main/ConfigurationMenuProvider.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\AdminBundle\Menu\Provider\Main\ConfigurationMenuProvider";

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
    let configuration = menu
        .call("addChild", &[&Value::from("configuration")])?
        .call(
            "setLabel",
            &[&Value::from("sylius.menu.admin.main.configuration.header")],
        )?
        .call(
            "setLabelAttribute",
            &[&Value::from("icon"), &Value::from("tabler:adjustments")],
        )?;
    configuration.call("addChild", &[&Value::from("channels"), &Value::from(php_array!["route" => "sylius_admin_channel_index", "extras" => Value::from(php_array!["routes" => Value::from(php_array![Value::from(php_array!["route" => "sylius_admin_channel_create"]), Value::from(php_array!["route" => "sylius_admin_channel_update"])])])])])?.call("setLabel", &[&Value::from("sylius.menu.admin.main.configuration.channels")])?.call("setLabelAttribute", &[&Value::from("icon"), &Value::from("tabler:arrows-shuffle")])?;
    configuration.call("addChild", &[&Value::from("countries"), &Value::from(php_array!["route" => "sylius_admin_country_index", "extras" => Value::from(php_array!["routes" => Value::from(php_array![Value::from(php_array!["route" => "sylius_admin_country_create"]), Value::from(php_array!["route" => "sylius_admin_country_update"])])])])])?.call("setLabel", &[&Value::from("sylius.menu.admin.main.configuration.countries")])?.call("setLabelAttribute", &[&Value::from("icon"), &Value::from("tabler:flag")])?;
    configuration.call("addChild", &[&Value::from("zones"), &Value::from(php_array!["route" => "sylius_admin_zone_index", "extras" => Value::from(php_array!["routes" => Value::from(php_array![Value::from(php_array!["route" => "sylius_admin_zone_create"]), Value::from(php_array!["route" => "sylius_admin_zone_update"])])])])])?.call("setLabel", &[&Value::from("sylius.menu.admin.main.configuration.zones")])?.call("setLabelAttribute", &[&Value::from("icon"), &Value::from("tabler:world")])?;
    configuration.call("addChild", &[&Value::from("currencies"), &Value::from(php_array!["route" => "sylius_admin_currency_index", "extras" => Value::from(php_array!["routes" => Value::from(php_array![Value::from(php_array!["route" => "sylius_admin_currency_create"]), Value::from(php_array!["route" => "sylius_admin_currency_update"])])])])])?.call("setLabel", &[&Value::from("sylius.menu.admin.main.configuration.currencies")])?.call("setLabelAttribute", &[&Value::from("icon"), &Value::from("tabler:currency-dollar")])?;
    configuration.call("addChild", &[&Value::from("exchange_rates"), &Value::from(php_array!["route" => "sylius_admin_exchange_rate_index", "extras" => Value::from(php_array!["routes" => Value::from(php_array![Value::from(php_array!["route" => "sylius_admin_exchange_rate_create"]), Value::from(php_array!["route" => "sylius_admin_exchange_rate_update"])])])])])?.call("setLabel", &[&Value::from("sylius.menu.admin.main.configuration.exchange_rates")])?.call("setLabelAttribute", &[&Value::from("icon"), &Value::from("tabler:adjustments")])?;
    configuration.call("addChild", &[&Value::from("locales"), &Value::from(php_array!["route" => "sylius_admin_locale_index", "extras" => Value::from(php_array!["routes" => Value::from(php_array![Value::from(php_array!["route" => "sylius_admin_locale_create"]), Value::from(php_array!["route" => "sylius_admin_locale_update"])])])])])?.call("setLabel", &[&Value::from("sylius.menu.admin.main.configuration.locales")])?.call("setLabelAttribute", &[&Value::from("icon"), &Value::from("tabler:bubble-text")])?;
    configuration.call("addChild", &[&Value::from("payment_methods"), &Value::from(php_array!["route" => "sylius_admin_payment_method_index", "extras" => Value::from(php_array!["routes" => Value::from(php_array![Value::from(php_array!["route" => "sylius_admin_payment_method_create"]), Value::from(php_array!["route" => "sylius_admin_payment_method_update"])])])])])?.call("setLabel", &[&Value::from("sylius.menu.admin.main.configuration.payment_methods")])?.call("setLabelAttribute", &[&Value::from("icon"), &Value::from("tabler:credit-card-pay")])?;
    configuration.call("addChild", &[&Value::from("shipping_methods"), &Value::from(php_array!["route" => "sylius_admin_shipping_method_index", "extras" => Value::from(php_array!["routes" => Value::from(php_array![Value::from(php_array!["route" => "sylius_admin_shipping_method_create"]), Value::from(php_array!["route" => "sylius_admin_shipping_method_update"])])])])])?.call("setLabel", &[&Value::from("sylius.menu.admin.main.configuration.shipping_methods")])?.call("setLabelAttribute", &[&Value::from("icon"), &Value::from("tabler:truck")])?;
    configuration.call("addChild", &[&Value::from("shipping_categories"), &Value::from(php_array!["route" => "sylius_admin_shipping_category_index", "extras" => Value::from(php_array!["routes" => Value::from(php_array![Value::from(php_array!["route" => "sylius_admin_shipping_category_create"]), Value::from(php_array!["route" => "sylius_admin_shipping_category_update"])])])])])?.call("setLabel", &[&Value::from("sylius.menu.admin.main.configuration.shipping_categories")])?.call("setLabelAttribute", &[&Value::from("icon"), &Value::from("tabler:layout-list")])?;
    configuration.call("addChild", &[&Value::from("tax_categories"), &Value::from(php_array!["route" => "sylius_admin_tax_category_index", "extras" => Value::from(php_array!["routes" => Value::from(php_array![Value::from(php_array!["route" => "sylius_admin_tax_category_create"]), Value::from(php_array!["route" => "sylius_admin_tax_category_update"])])])])])?.call("setLabel", &[&Value::from("sylius.menu.admin.main.configuration.tax_categories")])?.call("setLabelAttribute", &[&Value::from("icon"), &Value::from("tabler:tags")])?;
    configuration.call("addChild", &[&Value::from("tax_rates"), &Value::from(php_array!["route" => "sylius_admin_tax_rate_index", "extras" => Value::from(php_array!["routes" => Value::from(php_array![Value::from(php_array!["route" => "sylius_admin_tax_rate_create"]), Value::from(php_array!["route" => "sylius_admin_tax_rate_update"])])])])])?.call("setLabel", &[&Value::from("sylius.menu.admin.main.configuration.tax_rates")])?.call("setLabelAttribute", &[&Value::from("icon"), &Value::from("tabler:coins")])?;
    configuration.call("addChild", &[&Value::from("admin_users"), &Value::from(php_array!["route" => "sylius_admin_admin_user_index", "extras" => Value::from(php_array!["routes" => Value::from(php_array![Value::from(php_array!["route" => "sylius_admin_admin_user_create"]), Value::from(php_array!["route" => "sylius_admin_admin_user_update"])])])])])?.call("setLabel", &[&Value::from("sylius.menu.admin.main.configuration.admin_users")])?.call("setLabelAttribute", &[&Value::from("icon"), &Value::from("tabler:lock")])?;
    Ok(Value::Null)
}
