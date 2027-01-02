//! `ProductAttributeGrid`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/AdminBundle/Grid/ProductAttributeGrid.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\AdminBundle\Grid\ProductAttributeGrid";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Bundle\AdminBundle\Grid\ProductAttributeGridInterface"])
        .import(&[r"Sylius\Component\Grid\Builder\GridBuilderInterface"])
        .method("__invoke(GridBuilderInterface $gridBuilder): void", invoke)
        .register();
}

/// `__invoke()`.
fn invoke(_: &Value, args: &[Value]) -> Outcome {
    let grid_builder = &args[0];
    grid_builder.call("setRepositoryMethod", &[&Value::from("createListQueryBuilder"), &Value::from(php_array!["expr:service('sylius.context.locale').getLocaleCode()"])])?.call("setLimits", &[&Value::from(php_array![10, 25, 50])])?.call("addOrderBy", &[&Value::from("position"), &Value::from("asc")])?.call("withFields", &[&call_static(r"Sylius\Bundle\GridBundle\Builder\Field\TwigField", "create", &[&Value::from("name"), &Value::from("@SyliusAdmin/shared/grid/field/name.html.twig")])?.call("setLabel", &[&Value::from("sylius.ui.name")])?.call("withOptions", &[&Value::from(php_array!["vars" => Value::from(php_array!["th_class" => "w-75"])])])?, &call_static(r"Sylius\Bundle\GridBundle\Builder\Field\TwigField", "create", &[&Value::from("code"), &Value::from("@SyliusAdmin/shared/grid/field/code.html.twig")])?.call("setLabel", &[&Value::from("sylius.ui.code")])?.call("setSortable", &[&Value::from(true)])?.call("withOptions", &[&Value::from(php_array!["vars" => Value::from(php_array!["th_class" => "w-25"])])])?, &call_static(r"Sylius\Bundle\GridBundle\Builder\Field\TwigField", "create", &[&Value::from("type"), &Value::from("@SyliusUi/grid/field/label.html.twig")])?.call("setLabel", &[&Value::from("sylius.ui.type")])?.call("setSortable", &[&Value::from(true)])?, &call_static(r"Sylius\Bundle\GridBundle\Builder\Field\TwigField", "create", &[&Value::from("translatable"), &Value::from("@SyliusAdmin/shared/grid/field/boolean.html.twig")])?.call("setLabel", &[&Value::from("sylius.ui.translatable")])?.call("setSortable", &[&Value::from(true)])?, &call_static(r"Sylius\Bundle\GridBundle\Builder\Field\TwigField", "create", &[&Value::from("position"), &Value::from("@SyliusUi/grid/field/position.html.twig")])?.call("setLabel", &[&Value::from("sylius.ui.position")])?.call("setSortable", &[&Value::from(true)])?.call("withOptions", &[&Value::from(php_array!["vars" => Value::from(php_array!["th_class" => "w-1 text-center", "td_class" => "text-center"])])])?])?.call("withFilters", &[&call_static(r"Sylius\Bundle\GridBundle\Builder\Filter\StringFilter", "create", &[&Value::from("search"), &Value::from(php_array!["translations.name", "code"])])?.call("setLabel", &[&Value::from("sylius.ui.search")])?.call("setFormOptions", &[&Value::from(php_array!["type" => "contains"])])?, &call_static(r"Sylius\Bundle\GridBundle\Builder\Filter\SelectFilter", "create", &[&Value::from("type"), &Value::from(php_array!["sylius.ui.checkbox" => "checkbox", "sylius.ui.date" => "date", "sylius.ui.datetime" => "datetime", "sylius.ui.float" => "float", "sylius.ui.integer" => "integer", "sylius.ui.percent" => "percent", "sylius.ui.select" => "select", "sylius.ui.text" => "text", "sylius.ui.textarea" => "textarea"])])?.call("setLabel", &[&Value::from("sylius.ui.type")])?.call("addFormOption", &[&Value::from("multiple"), &Value::from(true)])?.call("addFormOption", &[&Value::from("autocomplete"), &Value::from(true)])?, &call_static(r"Sylius\Bundle\GridBundle\Builder\Filter\Filter", "create", &[&Value::from("translatable"), &Value::from("boolean")])?.call("setLabel", &[&Value::from("sylius.ui.translatable")])?])?.call("withMainActions", &[&call_static(r"Sylius\Bundle\GridBundle\Builder\Action\Action", "create", &[&Value::from("create"), &Value::from("create_product_attribute")])?])?.call("withItemActions", &[&call_static(r"Sylius\Bundle\GridBundle\Builder\Action\UpdateAction", "create", &[])?, &call_static(r"Sylius\Bundle\GridBundle\Builder\Action\DeleteAction", "create", &[])?])?.call("withBulkActions", &[&call_static(r"Sylius\Bundle\GridBundle\Builder\Action\DeleteAction", "create", &[])?])?;
    Ok(Value::Null)
}
