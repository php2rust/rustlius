//! `ProductOptionGrid`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/AdminBundle/Grid/ProductOptionGrid.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\AdminBundle\Grid\ProductOptionGrid";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Bundle\AdminBundle\Grid\ProductOptionGridInterface"])
        .import(&[r"Sylius\Component\Grid\Builder\GridBuilderInterface"])
        .method("__invoke(GridBuilderInterface $gridBuilder): void", invoke)
        .register();
}

/// `__invoke()`.
fn invoke(_: &Value, args: &[Value]) -> Outcome {
    let grid_builder = &args[0];
    grid_builder.call("setLimits", &[&Value::from(php_array![10, 25, 50])])?.call("setRepositoryMethod", &[&Value::from("createListQueryBuilder"), &Value::from(php_array!["expr:service('sylius.context.locale').getLocaleCode()"])])?.call("addOrderBy", &[&Value::from("position"), &Value::from("asc")])?.call("withFields", &[&call_static(r"Sylius\Bundle\GridBundle\Builder\Field\TwigField", "create", &[&Value::from("position"), &Value::from("@SyliusUi/grid/field/position.html.twig")])?.call("setLabel", &[&Value::from("sylius.ui.position")])?.call("setSortable", &[&Value::from(true)])?.call("withOptions", &[&Value::from(php_array!["vars" => Value::from(php_array!["th_class" => "w-1 text-center", "td_class" => "text-center"])])])?, &call_static(r"Sylius\Bundle\GridBundle\Builder\Field\TwigField", "create", &[&Value::from("name"), &Value::from("@SyliusAdmin/shared/grid/field/name.html.twig")])?.call("setLabel", &[&Value::from("sylius.ui.name")])?.call("setSortable", &[&Value::from(true), &Value::from("translation.name")])?.call("withOptions", &[&Value::from(php_array!["vars" => Value::from(php_array!["th_class" => "w-75"])])])?, &call_static(r"Sylius\Bundle\GridBundle\Builder\Field\TwigField", "create", &[&Value::from("code"), &Value::from("@SyliusAdmin/shared/grid/field/code.html.twig")])?.call("setLabel", &[&Value::from("sylius.ui.code")])?.call("setSortable", &[&Value::from(true)])?.call("withOptions", &[&Value::from(php_array!["vars" => Value::from(php_array!["th_class" => "w-25"])])])?])?.call("withFilters", &[&call_static(r"Sylius\Bundle\GridBundle\Builder\Filter\StringFilter", "create", &[&Value::from("search"), &Value::from(php_array!["code", "translation.name"])])?.call("setLabel", &[&Value::from("sylius.ui.search")])?.call("addFormOption", &[&Value::from("type"), &Value::from("contains")])?])?.call("withMainActions", &[&call_static(r"Sylius\Bundle\GridBundle\Builder\Action\CreateAction", "create", &[])?])?.call("withItemActions", &[&call_static(r"Sylius\Bundle\GridBundle\Builder\Action\UpdateAction", "create", &[])?, &call_static(r"Sylius\Bundle\GridBundle\Builder\Action\DeleteAction", "create", &[])?])?.call("withBulkActions", &[&call_static(r"Sylius\Bundle\GridBundle\Builder\Action\DeleteAction", "create", &[])?])?;
    Ok(Value::Null)
}
