//! `ZoneGrid`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/AdminBundle/Grid/ZoneGrid.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\AdminBundle\Grid\ZoneGrid";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Bundle\AdminBundle\Grid\ZoneGridInterface"])
        .import(&[r"Sylius\Component\Grid\Builder\GridBuilderInterface"])
        .method("__invoke(GridBuilderInterface $gridBuilder): void", invoke)
        .register();
}

/// `__invoke()`.
fn invoke(_: &Value, args: &[Value]) -> Outcome {
    let grid_builder = &args[0];
    grid_builder.call("setLimits", &[&Value::from(php_array![10, 25, 50])])?.call("addOrderBy", &[&Value::from("priority"), &Value::from("desc")])?.call("withFields", &[&call_static(r"Sylius\Bundle\GridBundle\Builder\Field\TwigField", "create", &[&Value::from("priority"), &Value::from("@SyliusAdmin/zone/grid/field/priority.html.twig")])?.call("setLabel", &[&Value::from("sylius.ui.priority")])?.call("setSortable", &[&Value::from(true)])?.call("withOptions", &[&Value::from(php_array!["vars" => Value::from(php_array!["th_class" => "w-1 text-center", "td_class" => "text-center"])])])?, &call_static(r"Sylius\Bundle\GridBundle\Builder\Field\TwigField", "create", &[&Value::from("name"), &Value::from("@SyliusAdmin/shared/grid/field/name.html.twig")])?.call("setLabel", &[&Value::from("sylius.ui.name")])?, &call_static(r"Sylius\Bundle\GridBundle\Builder\Field\TwigField", "create", &[&Value::from("code"), &Value::from("@SyliusAdmin/shared/grid/field/code.html.twig")])?.call("setLabel", &[&Value::from("sylius.ui.code")])?, &call_static(r"Sylius\Bundle\GridBundle\Builder\Field\TwigField", "create", &[&Value::from("type"), &Value::from("@SyliusAdmin/zone/grid/field/type.html.twig")])?.call("setLabel", &[&Value::from("sylius.ui.type")])?])?.call("withFilters", &[&call_static(r"Sylius\Bundle\GridBundle\Builder\Filter\StringFilter", "create", &[&Value::from("name")])?.call("setLabel", &[&Value::from("sylius.ui.name")])?, &call_static(r"Sylius\Bundle\GridBundle\Builder\Filter\StringFilter", "create", &[&Value::from("code")])?.call("setLabel", &[&Value::from("sylius.ui.code")])?])?.call("withMainActions", &[&call_static(r"Sylius\Bundle\GridBundle\Builder\Action\Action", "create", &[&Value::from("create"), &Value::from("links")])?.call("setLabel", &[&Value::from("sylius.ui.create")])?.call("setOptions", &[&Value::from(php_array!["class" => "primary", "icon" => "tabler:plus", "header" => Value::from(php_array!["icon" => "tabler:cube", "label" => "sylius.ui.type"]), "links" => Value::from(php_array!["country" => Value::from(php_array!["label" => "sylius.ui.zone_consisting_of_countries", "icon" => "tabler:plus", "route" => "sylius_admin_zone_create", "parameters" => Value::from(php_array!["type" => "country"])]), "province" => Value::from(php_array!["label" => "sylius.ui.zone_consisting_of_provinces", "icon" => "tabler:plus", "route" => "sylius_admin_zone_create", "parameters" => Value::from(php_array!["type" => "province"])]), "zone" => Value::from(php_array!["label" => "sylius.ui.zone_consisting_of_other_zones", "icon" => "tabler:plus", "route" => "sylius_admin_zone_create", "parameters" => Value::from(php_array!["type" => "zone"])])])])])?])?.call("withItemActions", &[&call_static(r"Sylius\Bundle\GridBundle\Builder\Action\UpdateAction", "create", &[])?, &call_static(r"Sylius\Bundle\GridBundle\Builder\Action\DeleteAction", "create", &[])?])?.call("withBulkActions", &[&call_static(r"Sylius\Bundle\GridBundle\Builder\Action\DeleteAction", "create", &[])?])?;
    Ok(Value::Null)
}
