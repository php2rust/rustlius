//! `AdminUserGrid`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/AdminBundle/Grid/AdminUserGrid.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\AdminBundle\Grid\AdminUserGrid";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Bundle\AdminBundle\Grid\AdminUserGridInterface"])
        .import(&[r"Sylius\Component\Grid\Builder\GridBuilderInterface"])
        .method("__invoke(GridBuilderInterface $gridBuilder): void", invoke)
        .register();
}

/// `__invoke()`.
fn invoke(_: &Value, args: &[Value]) -> Outcome {
    let grid_builder = &args[0];
    grid_builder.call("addOrderBy", &[&Value::from("createdAt"), &Value::from("desc")])?.call("setLimits", &[&Value::from(php_array![10, 25, 50])])?.call("withFields", &[&call_static(r"Sylius\Bundle\GridBundle\Builder\Field\TwigField", "create", &[&Value::from("email"), &Value::from("@SyliusAdmin/shared/grid/field/name.html.twig")])?.call("setLabel", &[&Value::from("sylius.ui.email")])?.call("setSortable", &[&Value::from(true)])?, &call_static(r"Sylius\Bundle\GridBundle\Builder\Field\StringField", "create", &[&Value::from("firstName")])?.call("setLabel", &[&Value::from("sylius.ui.first_name")])?.call("setSortable", &[&Value::from(true)])?, &call_static(r"Sylius\Bundle\GridBundle\Builder\Field\StringField", "create", &[&Value::from("lastName")])?.call("setLabel", &[&Value::from("sylius.ui.last_name")])?.call("setSortable", &[&Value::from(true)])?, &call_static(r"Sylius\Bundle\GridBundle\Builder\Field\StringField", "create", &[&Value::from("username")])?.call("setLabel", &[&Value::from("sylius.ui.username")])?.call("setSortable", &[&Value::from(true)])?, &call_static(r"Sylius\Bundle\GridBundle\Builder\Field\TwigField", "create", &[&Value::from("createdAt"), &Value::from("@SyliusAdmin/shared/grid/field/date.html.twig")])?.call("setLabel", &[&Value::from("sylius.ui.registration_date")])?.call("setSortable", &[&Value::from(true)])?.call("withOptions", &[&Value::from(php_array!["vars" => Value::from(php_array!["th_class" => "w-1 text-center"])])])?, &call_static(r"Sylius\Bundle\GridBundle\Builder\Field\TwigField", "create", &[&Value::from("enabled"), &Value::from("@SyliusAdmin/shared/grid/field/boolean.html.twig")])?.call("setLabel", &[&Value::from("sylius.ui.enabled")])?.call("setSortable", &[&Value::from(true)])?.call("withOptions", &[&Value::from(php_array!["vars" => Value::from(php_array!["th_class" => "w-1 text-center", "td_class" => "text-center"])])])?])?.call("withFilters", &[&call_static(r"Sylius\Bundle\GridBundle\Builder\Filter\StringFilter", "create", &[&Value::from("search"), &Value::from(php_array!["email", "username", "firstName", "lastName"])])?.call("setLabel", &[&Value::from("sylius.ui.search")])?, &call_static(r"Sylius\Bundle\GridBundle\Builder\Filter\BooleanFilter", "create", &[&Value::from("enabled")])?.call("setLabel", &[&Value::from("sylius.ui.enabled")])?])?.call("withMainActions", &[&call_static(r"Sylius\Bundle\GridBundle\Builder\Action\CreateAction", "create", &[])?])?.call("withItemActions", &[&call_static(r"Sylius\Bundle\GridBundle\Builder\Action\UpdateAction", "create", &[])?, &call_static(r"Sylius\Bundle\GridBundle\Builder\Action\DeleteAction", "create", &[])?])?.call("withBulkActions", &[&call_static(r"Sylius\Bundle\GridBundle\Builder\Action\DeleteAction", "create", &[])?])?;
    Ok(Value::Null)
}
