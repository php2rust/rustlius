//! `MainMenuBuilder`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/AdminBundle/Menu/MainMenuBuilder.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\AdminBundle\Menu\MainMenuBuilder";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .import(&[
            r"Knp\Menu\FactoryInterface",
            r"Knp\Menu\ItemInterface",
            r"Symfony\Component\EventDispatcher\EventDispatcherInterface",
            r"Symfony\Component\Routing\RouterInterface",
        ])
        .property("private FactoryInterface|MenuBuilderInterface $factory")
        .property("private ?EventDispatcherInterface $eventDispatcher")
        .property("private ?RouterInterface $router")
        .method(
            "__construct(\
                 FactoryInterface|MenuBuilderInterface $factory, ?EventDispatcherInterface \
                 $eventDispatcher = null, ?RouterInterface $router = null)",
            constructor,
        )
        .method("createMenu(array $options): ItemInterface", create_menu)
        .method(
            "private addDashboardItem(ItemInterface $menu): void",
            add_dashboard_item,
        )
        .method(
            "private addCatalogSubMenu(ItemInterface $menu): void",
            add_catalog_sub_menu,
        )
        .method(
            "private addCustomersSubMenu(ItemInterface $menu): void",
            add_customers_sub_menu,
        )
        .method(
            "private addMarketingSubMenu(ItemInterface $menu): void",
            add_marketing_sub_menu,
        )
        .method(
            "private addSalesSubMenu(ItemInterface $menu): void",
            add_sales_sub_menu,
        )
        .method(
            "private addConfigurationSubMenu(ItemInterface $menu): void",
            add_configuration_sub_menu,
        )
        .method(
            "private addOfficialSupportSubMenu(ItemInterface $menu): void",
            add_official_support_sub_menu,
        )
        .method(
            "private addAdministrationSubMenu(ItemInterface $menu): void",
            add_administration_sub_menu,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("factory", args[0].clone())?;
    this.set("eventDispatcher", args[1].clone())?;
    this.set("router", args[2].clone())?;
    Ok(Value::Null)
}

/// `createMenu()`.
fn create_menu(this: &Value, args: &[Value]) -> Outcome {
    let options = &args[0];
    if this
        .get("factory")?
        .is_a(r"Sylius\Bundle\AdminBundle\Menu\MenuBuilderInterface")
    {
        return this.get("factory")?.call("createMenu", &[options]);
    }
    php::trigger_deprecation(&[
        &Value::from("sylius/admin-bundle"),
        &Value::from("2.3"),
        &Value::from(
            "Passing an instance of \"%s\" as the first argument of \"%s\" is deprecated \
                 and will be removed in Sylius 3.0. Pass a \"%s\" instance instead.",
        ),
        &Value::from(r"Knp\Menu\FactoryInterface"),
        &Value::from(r"Sylius\Bundle\AdminBundle\Menu\MainMenuBuilder"),
        &Value::from(r"Sylius\Bundle\AdminBundle\Menu\MenuBuilderInterface"),
    ])?;
    assert::not_null(&[
        &this.get("eventDispatcher")?,
        &php::sprintf(&[
            &Value::from(
                "An instance of \"%s\" is required when passing a \"%s\" as the first argument \
                 of \"%s\".",
            ),
            &Value::from(r"Symfony\Component\EventDispatcher\EventDispatcherInterface"),
            &Value::from(r"Knp\Menu\FactoryInterface"),
            &Value::from(r"Sylius\Bundle\AdminBundle\Menu\MainMenuBuilder"),
        ])?,
    ])?;
    assert::not_null(&[
        &this.get("router")?,
        &php::sprintf(&[
            &Value::from(
                "An instance of \"%s\" is required when passing a \"%s\" as the first argument \
                 of \"%s\".",
            ),
            &Value::from(r"Symfony\Component\Routing\RouterInterface"),
            &Value::from(r"Knp\Menu\FactoryInterface"),
            &Value::from(r"Sylius\Bundle\AdminBundle\Menu\MainMenuBuilder"),
        ])?,
    ])?;
    let menu = this
        .get("factory")?
        .call("createItem", &[&Value::from("root")])?;
    this.call("addDashboardItem", &[&menu])?;
    this.call("addCatalogSubMenu", &[&menu])?;
    this.call("addSalesSubMenu", &[&menu])?;
    this.call("addCustomersSubMenu", &[&menu])?;
    this.call("addMarketingSubMenu", &[&menu])?;
    this.call("addConfigurationSubMenu", &[&menu])?;
    this.call("addOfficialSupportSubMenu", &[&menu])?;
    this.call("addAdministrationSubMenu", &[&menu])?;
    this.get("eventDispatcher")?.call(
        "dispatch",
        &[
            &construct(
                r"Sylius\Bundle\UiBundle\Menu\Event\MenuBuilderEvent",
                &[&this.get("factory")?, &menu],
            )?,
            &Value::from("sylius.menu.admin.main"),
        ],
    )?;
    Ok(menu)
}

/// `addDashboardItem()`.
fn add_dashboard_item(this: &Value, args: &[Value]) -> Outcome {
    let menu = &args[0];
    menu.call("addChild", &[&Value::from("dashboard")])?
        .call("setLabel", &[&Value::from("sylius.ui.dashboard")])?
        .call(
            "setLabelAttribute",
            &[&Value::from("icon"), &Value::from("tabler:dashboard")],
        )?
        .call(
            "setUri",
            &[&this
                .get("router")?
                .call("generate", &[&Value::from("sylius_admin_dashboard")])?],
        )?;
    Ok(Value::Null)
}

/// `addCatalogSubMenu()`.
fn add_catalog_sub_menu(_: &Value, args: &[Value]) -> Outcome {
    let menu = &args[0];
    let catalog = menu
        .call("addChild", &[&Value::from("catalog")])?
        .call(
            "setLabel",
            &[&Value::from("sylius.menu.admin.main.catalog.header")],
        )?
        .call(
            "setLabelAttribute",
            &[&Value::from("icon"), &Value::from("tabler:list-details")],
        )?
        .call(
            "setExtra",
            &[&Value::from("always_open"), &Value::from(true)],
        )?;
    catalog.call("addChild", &[&Value::from("taxons"), &Value::from(php_array!["route" => "sylius_admin_taxon_create", "extras" => Value::from(php_array!["routes" => Value::from(php_array![Value::from(php_array!["route" => "sylius_admin_taxon_create_for_parent"]), Value::from(php_array!["route" => "sylius_admin_taxon_update"])])])])])?.call("setLabel", &[&Value::from("sylius.menu.admin.main.catalog.taxons")])?.call("setLabelAttribute", &[&Value::from("icon"), &Value::from("tabler:folder")])?;
    catalog.call("addChild", &[&Value::from("products"), &Value::from(php_array!["route" => "sylius_admin_product_index", "extras" => Value::from(php_array!["routes" => Value::from(php_array![Value::from(php_array!["route" => "sylius_admin_product_create"]), Value::from(php_array!["route" => "sylius_admin_product_create_simple"]), Value::from(php_array!["route" => "sylius_admin_product_update"]), Value::from(php_array!["route" => "sylius_admin_product_show"]), Value::from(php_array!["route" => "sylius_admin_product_variant_index"]), Value::from(php_array!["route" => "sylius_admin_product_variant_create"]), Value::from(php_array!["route" => "sylius_admin_product_variant_update"]), Value::from(php_array!["route" => "sylius_admin_product_variant_generate"])])])])])?.call("setLabel", &[&Value::from("sylius.menu.admin.main.catalog.products")])?.call("setLabelAttribute", &[&Value::from("icon"), &Value::from("tabler:cube")])?;
    catalog
        .call(
            "addChild",
            &[
                &Value::from("inventory"),
                &Value::from(php_array!["route" => "sylius_admin_inventory_index"]),
            ],
        )?
        .call(
            "setLabel",
            &[&Value::from("sylius.menu.admin.main.catalog.inventory")],
        )?
        .call(
            "setLabelAttribute",
            &[&Value::from("icon"), &Value::from("tabler:history")],
        )?;
    catalog.call("addChild", &[&Value::from("attributes"), &Value::from(php_array!["route" => "sylius_admin_product_attribute_index", "extras" => Value::from(php_array!["routes" => Value::from(php_array![Value::from(php_array!["route" => "sylius_admin_product_attribute_create"]), Value::from(php_array!["route" => "sylius_admin_product_attribute_update"])])])])])?.call("setLabel", &[&Value::from("sylius.menu.admin.main.catalog.attributes")])?.call("setLabelAttribute", &[&Value::from("icon"), &Value::from("tabler:cube-spark")])?;
    catalog.call("addChild", &[&Value::from("options"), &Value::from(php_array!["route" => "sylius_admin_product_option_index", "extras" => Value::from(php_array!["routes" => Value::from(php_array![Value::from(php_array!["route" => "sylius_admin_product_option_create"]), Value::from(php_array!["route" => "sylius_admin_product_option_update"])])])])])?.call("setLabel", &[&Value::from("sylius.menu.admin.main.catalog.options")])?.call("setLabelAttribute", &[&Value::from("icon"), &Value::from("tabler:settings")])?;
    catalog.call("addChild", &[&Value::from("association_types"), &Value::from(php_array!["route" => "sylius_admin_product_association_type_index", "extras" => Value::from(php_array!["routes" => Value::from(php_array![Value::from(php_array!["route" => "sylius_admin_product_association_type_create"]), Value::from(php_array!["route" => "sylius_admin_product_association_type_update"])])])])])?.call("setLabel", &[&Value::from("sylius.menu.admin.main.catalog.association_types")])?.call("setLabelAttribute", &[&Value::from("icon"), &Value::from("tabler:subtask")])?;
    Ok(Value::Null)
}

/// `addCustomersSubMenu()`.
fn add_customers_sub_menu(_: &Value, args: &[Value]) -> Outcome {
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

/// `addMarketingSubMenu()`.
fn add_marketing_sub_menu(_: &Value, args: &[Value]) -> Outcome {
    let menu = &args[0];
    let marketing = menu
        .call("addChild", &[&Value::from("marketing")])?
        .call(
            "setLabel",
            &[&Value::from("sylius.menu.admin.main.marketing.header")],
        )?
        .call(
            "setLabelAttribute",
            &[&Value::from("icon"), &Value::from("tabler:percentage")],
        )?;
    marketing.call("addChild", &[&Value::from("promotions"), &Value::from(php_array!["route" => "sylius_admin_promotion_index", "extras" => Value::from(php_array!["routes" => Value::from(php_array![Value::from(php_array!["route" => "sylius_admin_promotion_create"]), Value::from(php_array!["route" => "sylius_admin_promotion_update"]), Value::from(php_array!["route" => "sylius_admin_promotion_coupon_index"]), Value::from(php_array!["route" => "sylius_admin_promotion_coupon_create"]), Value::from(php_array!["route" => "sylius_admin_promotion_coupon_update"]), Value::from(php_array!["route" => "sylius_admin_promotion_coupon_generate"])])])])])?.call("setLabel", &[&Value::from("sylius.menu.admin.main.marketing.cart_promotions")])?.call("setLabelAttribute", &[&Value::from("icon"), &Value::from("tabler:shopping-cart-down")])?;
    marketing.call("addChild", &[&Value::from("catalog_promotions"), &Value::from(php_array!["route" => "sylius_admin_catalog_promotion_index", "extras" => Value::from(php_array!["routes" => Value::from(php_array![Value::from(php_array!["route" => "sylius_admin_catalog_promotion_create"]), Value::from(php_array!["route" => "sylius_admin_catalog_promotion_update"]), Value::from(php_array!["route" => "sylius_admin_catalog_promotion_show"])])])])])?.call("setLabel", &[&Value::from("sylius.menu.admin.main.marketing.catalog_promotions")])?.call("setLabelAttribute", &[&Value::from("icon"), &Value::from("tabler:bookmark")])?;
    marketing.call("addChild", &[&Value::from("product_reviews"), &Value::from(php_array!["route" => "sylius_admin_product_review_index", "extras" => Value::from(php_array!["routes" => Value::from(php_array![Value::from(php_array!["route" => "sylius_admin_product_review_update"])])])])])?.call("setLabel", &[&Value::from("sylius.menu.admin.main.marketing.product_reviews")])?.call("setLabelAttribute", &[&Value::from("icon"), &Value::from("tabler:news")])?;
    Ok(Value::Null)
}

/// `addSalesSubMenu()`.
fn add_sales_sub_menu(_: &Value, args: &[Value]) -> Outcome {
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

/// `addConfigurationSubMenu()`.
fn add_configuration_sub_menu(_: &Value, args: &[Value]) -> Outcome {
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

/// `addOfficialSupportSubMenu()`.
#[expect(clippy::too_many_lines, reason = "one method of PHP")]
fn add_official_support_sub_menu(_: &Value, args: &[Value]) -> Outcome {
    let menu = &args[0];
    let configuration = menu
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
    configuration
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
    configuration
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
    configuration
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
    configuration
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
    configuration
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

/// `addAdministrationSubMenu()`.
fn add_administration_sub_menu(_: &Value, args: &[Value]) -> Outcome {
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
