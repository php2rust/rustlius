//! `InventoryGrid`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/AdminBundle/Grid/InventoryGrid.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\AdminBundle\Grid\InventoryGrid";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Bundle\AdminBundle\Grid\InventoryGridInterface"])
        .import(&[r"Sylius\Component\Grid\Builder\GridBuilderInterface"])
        .property("private readonly string $productClass")
        .method("__construct(string $productClass)", constructor)
        .method("__invoke(GridBuilderInterface $gridBuilder): void", invoke)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("productClass", args[0].clone())?;
    Ok(Value::Null)
}

/// `__invoke()`.
fn invoke(this: &Value, args: &[Value]) -> Outcome {
    let grid_builder = &args[0];
    grid_builder.call("setLimits", &[&Value::from(php_array![10, 25, 50])])?.call("addOrderBy", &[&Value::from("name"), &Value::from("asc")])?.call("setRepositoryMethod", &[&Value::from("createInventoryListQueryBuilder"), &Value::from(php_array!["expr:service('sylius.context.locale').getLocaleCode()"])])?.call("withFields", &[&call_static(r"Sylius\Bundle\GridBundle\Builder\Field\TwigField", "create", &[&Value::from("name"), &Value::from("@SyliusAdmin/inventory/grid/field/name.html.twig")])?.call("setLabel", &[&Value::from("sylius.ui.name")])?.call("setPath", &[&Value::from(".")])?.call("setSortable", &[&Value::from(true), &Value::from("product.translations.name")])?.call("withOptions", &[&Value::from(php_array!["vars" => Value::from(php_array!["th_class" => "w-75"])])])?, &call_static(r"Sylius\Bundle\GridBundle\Builder\Field\TwigField", "create", &[&Value::from("code"), &Value::from("@SyliusAdmin/shared/grid/field/code.html.twig")])?.call("setLabel", &[&Value::from("sylius.ui.code")])?.call("setSortable", &[&Value::from(true)])?.call("withOptions", &[&Value::from(php_array!["vars" => Value::from(php_array!["th_class" => "w-25"])])])?, &call_static(r"Sylius\Bundle\GridBundle\Builder\Field\TwigField", "create", &[&Value::from("inventory"), &Value::from("@SyliusAdmin/inventory/grid/field/inventory.html.twig")])?.call("setLabel", &[&Value::from("sylius.ui.inventory")])?.call("setPath", &[&Value::from(".")])?])?.call("withFilters", &[&call_static(r"Sylius\Bundle\GridBundle\Builder\Filter\Filter", "create", &[&Value::from("code"), &Value::from("string")])?.call("setLabel", &[&Value::from("sylius.ui.code")])?, &call_static(r"Sylius\Bundle\GridBundle\Builder\Filter\Filter", "create", &[&Value::from("name"), &Value::from("string")])?.call("setLabel", &[&Value::from("sylius.ui.name")])?.call("setOptions", &[&Value::from(php_array!["fields" => Value::from(php_array!["translation.name"])])])?, &call_static(r"Sylius\Bundle\GridBundle\Builder\Filter\Filter", "create", &[&Value::from("product"), &Value::from("ux_translatable_autocomplete")])?.call("setLabel", &[&Value::from("sylius.ui.product")])?.call("setFormOptions", &[&Value::from(php_array!["multiple" => false, "extra_options" => Value::from(php_array!["class" => this.get("productClass")?, "translation_fields" => Value::from(php_array!["name"]), "choice_label" => "name"])])])?.call("setOptions", &[&Value::from(php_array!["fields" => Value::from(php_array!["product.id"])])])?])?.call("withItemActions", &[&call_static(r"Sylius\Bundle\GridBundle\Builder\Action\Action", "create", &[&Value::from("update_product"), &Value::from("update")])?.call("setOptions", &[&Value::from(php_array!["link" => Value::from(php_array!["route" => "sylius_admin_product_update", "parameters" => Value::from(php_array!["id" => "resource.product.id"])])])])?.call("setLabel", &[&Value::from("sylius.ui.edit_product")])?, &call_static(r"Sylius\Bundle\GridBundle\Builder\Action\UpdateAction", "create", &[&Value::from(php_array!["link" => Value::from(php_array!["parameters" => Value::from(php_array!["id" => "resource.id", "productId" => "resource.product.id"])])])])?])?;
    Ok(Value::Null)
}
