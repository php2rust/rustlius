//! `CatalogMenuProvider`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/AdminBundle/Menu/Provider/Main/CatalogMenuProvider.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\AdminBundle\Menu\Provider\Main\CatalogMenuProvider";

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
